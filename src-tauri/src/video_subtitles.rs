// video_subtitles.rs - Proxy sottotitoli con conversione al volo da SubRip (.srt) a WebVTT (.vtt)
use std::fs;
use std::io::Cursor;
use tiny_http::{Header, Response, StatusCode};

use crate::gdrive_auth::get_valid_access_token;
use crate::gdrive_nav::{extract_file_id, is_gdrive_path};

/// Converte un testo SubRip (.srt) in formato WebVTT valido per il tag HTML5 `<track>`
fn srt_to_vtt(raw: &str) -> String {
    let cleaned = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    if cleaned.trim_start().starts_with("WEBVTT") {
        return cleaned;
    }
    let mut out = String::with_capacity(cleaned.len() + 16);
    out.push_str("WEBVTT\n\n");
    for line in cleaned.lines() {
        // Nei timestamp SRT la frazione di secondo usa la virgola: 00:01:23,450 --> 00:01:25,000
        if line.contains("-->") {
            out.push_str(&line.replace(',', "."));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Scarica il file sottotitoli da Google Drive oppure lo legge dal filesystem locale
fn fetch_subtitle_text(uri: &str) -> Result<String, u16> {
    if !is_gdrive_path(uri) {
        return fs::read_to_string(uri).map_err(|_| 404);
    }
    let file_id = extract_file_id(uri).ok_or(404u16)?;
    let token = get_valid_access_token().map_err(|_| 401u16)?;
    let url = format!("https://www.googleapis.com/drive/v3/files/{file_id}?alt=media&supportsAllDrives=true");
    let resp = reqwest::blocking::Client::new()
        .get(&url)
        .bearer_auth(&token)
        .send()
        .map_err(|_| 502u16)?;
    if !resp.status().is_success() {
        return Err(resp.status().as_u16());
    }
    let bytes = resp.bytes().map_err(|_| 502u16)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Risponde alle richieste HTTP `/subtitle?path=...` con Content-Type `text/vtt; charset=utf-8`
pub fn serve_subtitle(request: tiny_http::Request, uri: &str) {
    let raw = match fetch_subtitle_text(uri) {
        Ok(txt) => txt,
        Err(code) => {
            let _ = request.respond(Response::empty(code));
            return;
        }
    };
    let vtt = srt_to_vtt(&raw);
    let data = vtt.into_bytes();
    let len = data.len();
    let _ = request.respond(Response::new(
        StatusCode(200),
        vec![
            Header::from_bytes(&b"Content-Type"[..], &b"text/vtt; charset=utf-8"[..]).unwrap(),
            Header::from_bytes(&b"Content-Length"[..], len.to_string().as_bytes()).unwrap(),
            Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
        ],
        Cursor::new(data),
        Some(len),
        None,
    ));
}
