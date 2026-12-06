// gdrive_proxy.rs - Reverse proxy HTTP locale con streaming Zero-RAM e HTTP 206 Range per Google Drive
use once_cell::sync::Lazy;
use std::time::Duration;
use tiny_http::{Header, Response, StatusCode};

use crate::gdrive_auth::get_valid_access_token;
use crate::gdrive_nav::extract_file_id;

/// Client HTTP condiviso con Keep-Alive e timeout idle ridotto per evitare socket morti su Wi-Fi TV
static PROXY_CLIENT: Lazy<reqwest::blocking::Client> = Lazy::new(|| {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .pool_idle_timeout(Duration::from_secs(20))
        .tcp_keepalive(Some(Duration::from_secs(15)))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
});

/// Deduce il MIME type dall'estensione del file presente nell'URI virtuale `gdrive://...`
fn mime_from_uri(uri: &str, is_cover: bool) -> &'static str {
    let ext = uri.rsplit('.').next().unwrap_or("").to_lowercase();
    if is_cover {
        return match ext.as_str() {
            "png" => "image/png",
            "webp" => "image/webp",
            _ => "image/jpeg",
        };
    }
    match ext.as_str() {
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        "m4a" | "aac" => "audio/mp4",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "ogv" => "video/ogg",
        _ => "audio/mpeg",
    }
}

/// Inoltra una richiesta audio o copertina verso Google Drive API v3 con header Bearer e Range HTTP 206
pub fn proxy_gdrive_media(request: tiny_http::Request, uri: &str, is_cover: bool) {
    // Le copertine su Drive sono esposte solo tramite URI espliciti `gdrive://cover/...`
    if is_cover && !uri.starts_with("gdrive://cover/") {
        let _ = request.respond(Response::empty(404));
        return;
    }

    let Some(file_id) = extract_file_id(uri) else {
        let _ = request.respond(Response::empty(404));
        return;
    };

    let Ok(token) = get_valid_access_token() else {
        let _ = request.respond(Response::empty(401));
        return;
    };

    let range_header = request
        .headers()
        .iter()
        .find(|h| h.field.equiv("Range"))
        .map(|h| h.value.as_str().to_string());

    let drive_url = format!(
        "https://www.googleapis.com/drive/v3/files/{file_id}?alt=media&supportsAllDrives=true"
    );

    let send_upstream = |tok: &str| {
        let mut req = PROXY_CLIENT.get(&drive_url).bearer_auth(tok);
        if let Some(ref r) = range_header { req = req.header("Range", r.as_str()); }
        req.send()
    };

    let Ok(mut upstream_resp) = send_upstream(&token) else {
        let _ = request.respond(Response::empty(502));
        return;
    };

    // Se Google restituisce 401 (token scaduto in anticipo), forza il refresh e ritenta una volta
    if upstream_resp.status().as_u16() == 401 {
        let mut cfg = crate::gdrive_store::get_config();
        cfg.access_token = None;
        cfg.expires_at = 0;
        let _ = crate::gdrive_store::save_config(cfg);
        if let Ok(fresh) = get_valid_access_token() {
            if let Ok(retry_resp) = send_upstream(&fresh) { upstream_resp = retry_resp; }
        }
    }

    let status_code = upstream_resp.status().as_u16();
    if status_code != 200 && status_code != 206 {
        let _ = request.respond(Response::empty(status_code));
        return;
    }

    let upstream_ct = upstream_resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .filter(|ct| !ct.contains("octet-stream"))
        .map(|s| s.to_string())
        .unwrap_or_else(|| mime_from_uri(uri, is_cover).to_string());

    let content_range = upstream_resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let content_len = upstream_resp.content_length().and_then(|l| usize::try_from(l).ok());

    let mut headers = vec![
        Header::from_bytes(&b"Content-Type"[..], upstream_ct.as_bytes()).unwrap(),
        Header::from_bytes(&b"Accept-Ranges"[..], &b"bytes"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
    ];
    if let Some(ref cr) = content_range {
        if let Ok(h) = Header::from_bytes(&b"Content-Range"[..], cr.as_bytes()) {
            headers.push(h);
        }
    }
    if is_cover {
        if let Ok(h) = Header::from_bytes(&b"Cache-Control"[..], &b"public, max-age=86400"[..]) {
            headers.push(h);
        }
    }

    // Streaming diretto Zero-RAM: reqwest::blocking::Response implementa std::io::Read
    let _ = request.respond(Response::new(
        StatusCode(status_code),
        headers,
        upstream_resp,
        content_len,
        None,
    ));
}
