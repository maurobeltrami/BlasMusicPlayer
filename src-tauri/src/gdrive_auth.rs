// gdrive_auth.rs - Flusso OAuth 2.0 con PKCE (RFC 7636) e rinnovo automatico token Google
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use once_cell::sync::Lazy;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::Mutex;
use tiny_http::{Header, Response, StatusCode};
use url::Url;

use crate::gdrive_store::{get_config, now_unix_secs, save_config};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/drive.readonly";

struct PendingOAuth { state: String, code_verifier: String, redirect_uri: String }

#[derive(Deserialize)]
struct TokenResp { access_token: String, expires_in: Option<u64>, refresh_token: Option<String> }

static PENDING: Lazy<Mutex<Option<PendingOAuth>>> = Lazy::new(|| Mutex::new(None));
static REFRESH_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));
static LAST_ERROR: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

/// Genera byte crittograficamente casuali codificati in Base64 URL-safe senza padding
fn random_urlsafe(len: usize) -> Result<String, String> {
    let mut buf = vec![0u8; len];
    getrandom::getrandom(&mut buf).map_err(|e| format!("Errore entropia: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

/// Calcola il code_challenge PKCE S256: BASE64URL(SHA256(code_verifier))
fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Restituisce e azzera l'eventuale ultimo errore di callback OAuth
pub fn take_last_auth_error() -> Option<String> {
    LAST_ERROR.lock().ok().and_then(|mut g| g.take())
}

/// Invia una richiesta POST form-urlencoded all'endpoint token di Google
fn post_token_form(form: &[(&str, String)]) -> Result<TokenResp, String> {
    let resp = reqwest::blocking::Client::new().post(TOKEN_URL).form(form).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Errore token Google ({}): {}", resp.status(), resp.text().unwrap_or_default()));
    }
    resp.json::<TokenResp>().map_err(|e| e.to_string())
}

/// Costruisce l'URL di autorizzazione Google OAuth 2.0 + PKCE con callback sul server locale
pub fn start_oauth_session() -> Result<String, String> {
    let cfg = get_config();
    let client_id = cfg.client_id.trim();
    if client_id.is_empty() { return Err("Inserisci prima il tuo Client ID Google.".into()); }
    let port = crate::server::get_server_port();
    if port == 0 { return Err("Server HTTP locale non pronto per il callback OAuth.".into()); }

    let redirect_uri = format!("http://127.0.0.1:{port}/oauth/callback");
    let state = random_urlsafe(24)?;
    let code_verifier = random_urlsafe(48)?;
    let challenge = pkce_challenge(&code_verifier);

    if let Ok(mut e) = LAST_ERROR.lock() { *e = None; }
    if let Ok(mut g) = PENDING.lock() {
        *g = Some(PendingOAuth { state: state.clone(), code_verifier, redirect_uri: redirect_uri.clone() });
    }

    let mut url = Url::parse(AUTH_URL).map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id).append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code").append_pair("scope", SCOPE)
        .append_pair("access_type", "offline").append_pair("prompt", "consent")
        .append_pair("code_challenge", &challenge).append_pair("code_challenge_method", "S256")
        .append_pair("state", &state);
    Ok(url.to_string())
}

/// Gestisce il redirect `/oauth/callback` da Google, verifica lo state CSRF e scambia il codice
pub fn handle_oauth_callback(request: tiny_http::Request) {
    let raw_url = format!("http://127.0.0.1{}", request.url());
    let (status, title, body) = match process_callback_url(&raw_url) {
        Ok(()) => (200, "Collegamento Riuscito!", "Google Drive e' collegato a BlasMusicPlayer. Puoi chiudere questa scheda e tornare all'app.".to_string()),
        Err(msg) => {
            if let Ok(mut e) = LAST_ERROR.lock() { *e = Some(msg.clone()); }
            (400, "Errore Autenticazione", msg)
        }
    };
    let html = format!(
        "<!doctype html><html lang='it'><head><meta charset='utf-8'><title>{title}</title></head>\
         <body style='font-family:sans-serif;background:#121212;color:#eee;text-align:center;padding:48px'>\
         <h1 style='color:#1DB954'>{title}</h1><p>{body}</p></body></html>"
    );
    let hdr = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
    let _ = request.respond(Response::from_string(html).with_status_code(StatusCode(status)).with_header(hdr));
}

pub fn process_callback_url(full_url: &str) -> Result<(), String> {
    let parsed = Url::parse(full_url).map_err(|e| format!("URL callback non valido: {e}"))?;
    let (mut code, mut state, mut err_param) = (None, None, None);
    for (k, v) in parsed.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            "error" => err_param = Some(v.into_owned()),
            _ => {}
        }
    }
    if let Some(e) = err_param { return Err(format!("Autorizzazione negata da Google: {e}")); }
    let code = code.ok_or("Codice OAuth mancante nella risposta.")?;
    let pending = PENDING.lock().ok().and_then(|mut g| g.take()).ok_or("Sessione OAuth scaduta.")?;
    if state.as_deref() != Some(pending.state.as_str()) { return Err("Verifica di sicurezza CSRF fallita.".into()); }

    let mut cfg = get_config();
    let mut form = vec![
        ("code", code), ("client_id", cfg.client_id.trim().to_string()),
        ("redirect_uri", pending.redirect_uri), ("grant_type", "authorization_code".into()),
        ("code_verifier", pending.code_verifier),
    ];
    if !cfg.client_secret.trim().is_empty() { form.push(("client_secret", cfg.client_secret.trim().to_string())); }

    let tok = post_token_form(&form)?;
    cfg.access_token = Some(tok.access_token);
    if tok.refresh_token.is_some() { cfg.refresh_token = tok.refresh_token; }
    cfg.expires_at = now_unix_secs() + tok.expires_in.unwrap_or(3600);
    save_config(cfg)
}

/// Restituisce un `access_token` valido, rinnovandolo in modo trasparente se vicino alla scadenza
pub fn get_valid_access_token() -> Result<String, String> {
    let cfg = get_config();
    if let Some(tok) = cfg.access_token.clone() { if now_unix_secs() + 60 < cfg.expires_at { return Ok(tok); } }
    let _guard = REFRESH_LOCK.lock().map_err(|_| "Lock refresh non disponibile".to_string())?;
    let mut cfg = get_config();
    if let Some(tok) = cfg.access_token.clone() { if now_unix_secs() + 60 < cfg.expires_at { return Ok(tok); } }
    let refresh = cfg.refresh_token.clone().ok_or("Sessione Google Drive non attiva.")?;
    let mut form = vec![
        ("client_id", cfg.client_id.trim().to_string()),
        ("refresh_token", refresh), ("grant_type", "refresh_token".into()),
    ];
    if !cfg.client_secret.trim().is_empty() { form.push(("client_secret", cfg.client_secret.trim().to_string())); }

    let tok = post_token_form(&form)?;
    cfg.access_token = Some(tok.access_token.clone());
    cfg.expires_at = now_unix_secs() + tok.expires_in.unwrap_or(3600);
    save_config(cfg)?;
    Ok(tok.access_token)
}
