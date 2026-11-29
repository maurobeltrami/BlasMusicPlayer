// tv_lan_setup.rs - Server LAN effimero con PIN 4 cifre per configurare Google Drive su Android TV
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::gdrive_auth::{process_callback_url, start_oauth_session};
use crate::gdrive_sync::sync_drive_library;
use crate::tv_profile_io::import_config_from_json;

#[derive(Serialize, Clone, Default)]
pub struct LanSetupInfo {
    pub active: bool,
    pub url: String,
    pub ip: String,
    pub port: u16,
    pub pin: String,
    pub last_message: Option<String>,
}

struct ActiveSession { info: LanSetupInfo, stop_flag: Arc<AtomicBool> }
static SESSION: Lazy<Mutex<Option<ActiveSession>>> = Lazy::new(|| Mutex::new(None));

#[derive(Deserialize)]
struct ImportPayload {
    pin: String,
    raw_json: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    folder_query: Option<String>,
}
#[derive(Deserialize)]
struct CallbackPayload { pin: String, callback_url: String }

/// Rileva l'IP LAN della TV senza inviare pacchetti (socket UDP connesso a 8.8.8.8:80)
fn detect_lan_ip() -> String {
    UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("8.8.8.8:80")?; s.local_addr() })
        .map(|a| a.ip().to_string()).unwrap_or_else(|_| "127.0.0.1".to_string())
}

/// Genera un PIN numerico crittograficamente casuale a 4 cifre (1000..9999)
fn generate_pin() -> String {
    let mut b = [0u8; 2];
    let _ = getrandom::getrandom(&mut b);
    format!("{:04}", 1000 + (u16::from_be_bytes(b) % 9000))
}

fn set_msg(msg: String) { if let Ok(mut g) = SESSION.lock() { if let Some(s) = g.as_mut() { s.info.last_message = Some(msg); } } }

fn reply_json(req: Request, status: u16, body: Value) {
    let hdr = Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..]).unwrap();
    let _ = req.respond(Response::from_string(body.to_string()).with_status_code(StatusCode(status)).with_header(hdr));
}

fn finish_sync(req: Request, prefix: &str) {
    match sync_drive_library() {
        Ok(idx) => {
            let n = idx.files.iter().filter(|f| !f.is_cover).count();
            let msg = format!("{prefix} Trovati {n} brani in \"{}\".", idx.root_name);
            set_msg(msg.clone());
            reply_json(req, 200, json!({ "ok": true, "connected": true, "message": msg }));
        }
        Err(e) => reply_json(req, 500, json!({ "ok": false, "message": format!("Token salvato ma sync fallita: {e}") })),
    }
}

fn handle_import(req: Request, body: &str, pin: &str) {
    let Ok(p) = serde_json::from_str::<ImportPayload>(body) else {
        return reply_json(req, 400, json!({ "ok": false, "message": "Richiesta JSON non valida." }));
    };
    if p.pin.trim() != pin {
        return reply_json(req, 403, json!({ "ok": false, "message": "PIN errato: controlla il codice sulla TV." }));
    }
    let res = if let Some(raw) = p.raw_json.as_deref().filter(|s| !s.trim().is_empty()) {
        import_config_from_json(raw, p.folder_query.as_deref())
    } else {
        let syn = json!({ "client_id": p.client_id.unwrap_or_default(), "client_secret": p.client_secret.unwrap_or_default(), "folder_query": p.folder_query.unwrap_or_else(|| "Music".into()) }).to_string();
        import_config_from_json(&syn, None)
    };
    match res {
        Ok(true) => finish_sync(req, "Collegato!"),
        Ok(false) => {
            let auth_url = start_oauth_session().ok();
            set_msg("Codici ricevuti dal telefono! Completa il login Google.".into());
            reply_json(req, 200, json!({ "ok": true, "connected": false, "auth_url": auth_url, "message": "Codici salvati sulla TV! Ora completa l'accesso Google qui sotto." }));
        }
        Err(e) => reply_json(req, 400, json!({ "ok": false, "message": e })),
    }
}

fn handle_lan_request(mut req: Request, pin: &str) {
    let url = req.url().to_string();
    if *req.method() == Method::Get && (url == "/" || url.starts_with("/setup")) {
        let hdr = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
        let _ = req.respond(Response::from_string(crate::tv_lan_html::render_setup_page()).with_header(hdr));
        return;
    }
    if *req.method() != Method::Post { let _ = req.respond(Response::empty(404)); return; }
    let mut body = String::new();
    let _ = req.as_reader().read_to_string(&mut body);
    if url == "/api/import" { return handle_import(req, &body, pin); }
    if url == "/api/oauth-callback" {
        let Ok(p) = serde_json::from_str::<CallbackPayload>(&body) else {
            return reply_json(req, 400, json!({ "ok": false, "message": "Payload callback non valido." }));
        };
        if p.pin.trim() != pin { return reply_json(req, 403, json!({ "ok": false, "message": "PIN errato." })); }
        return match process_callback_url(&p.callback_url) {
            Ok(()) => finish_sync(req, "Accesso completato!"),
            Err(e) => reply_json(req, 400, json!({ "ok": false, "message": e })),
        };
    }
    let _ = req.respond(Response::empty(404));
}

/// Avvia (o riutilizza) il server LAN temporaneo su porta 8765 (fallback porta effimera)
pub fn start_lan_setup() -> Result<LanSetupInfo, String> {
    if let Ok(g) = SESSION.lock() { if let Some(s) = g.as_ref() { return Ok(s.info.clone()); } }
    let server = Server::http("0.0.0.0:8765").or_else(|_| Server::http("0.0.0.0:0"))
        .map_err(|e| format!("Impossibile avviare server LAN: {e}"))?;
    let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(8765);
    let (ip, pin) = (detect_lan_ip(), generate_pin());
    let info = LanSetupInfo { active: true, url: format!("http://{ip}:{port}/setup"), ip, port, pin: pin.clone(), last_message: None };
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_clone = stop_flag.clone();
    std::thread::spawn(move || {
        while !stop_clone.load(Ordering::Relaxed) {
            if let Ok(Some(req)) = server.recv_timeout(Duration::from_millis(350)) {
                let pin_c = pin.clone();
                std::thread::spawn(move || handle_lan_request(req, &pin_c));
            }
        }
    });
    if let Ok(mut g) = SESSION.lock() { *g = Some(ActiveSession { info: info.clone(), stop_flag }); }
    Ok(info)
}

/// Arresta il server LAN temporaneo liberando immediatamente la porta sulla rete locale
pub fn stop_lan_setup() {
    if let Ok(mut g) = SESSION.lock() { if let Some(s) = g.take() { s.stop_flag.store(true, Ordering::Relaxed); } }
}

/// Restituisce lo stato corrente della sessione di setup LAN
pub fn get_lan_setup_status() -> LanSetupInfo {
    SESSION.lock().ok().and_then(|g| g.as_ref().map(|s| s.info.clone())).unwrap_or_default()
}
