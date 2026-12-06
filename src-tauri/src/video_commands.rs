// video_commands.rs - Comandi IPC Tauri per la sezione Cinema/Video, sync Drive 'blastv' e progresso visione
use crate::gdrive_store::now_unix_secs;
use crate::server::get_server_port;
use crate::video_catalog::build_video_catalog;
use crate::video_models::{VideoCatalogDto, VideoProgress};
use crate::video_store::{get_video_config, save_video_config, upsert_progress};
use crate::video_sync::sync_video_library;

/// Restituisce l'intero catalogo Video costruito istantaneamente dalla cache RAM
#[tauri::command]
pub fn video_get_catalog() -> VideoCatalogDto {
    build_video_catalog()
}

/// Salva la configurazione Video locale (nome/link cartella Drive e TMDB API Key opzionale)
#[tauri::command]
pub fn video_save_config(video_folder_query: String, tmdb_api_key: String) -> Result<VideoCatalogDto, String> {
    let mut cfg = get_video_config();
    let trimmed_folder = video_folder_query.trim();
    cfg.video_folder_query = if trimmed_folder.is_empty() { "blastv".into() } else { trimmed_folder.into() };
    let trimmed_key = tmdb_api_key.trim();
    if !trimmed_key.is_empty() {
        cfg.tmdb_api_key = trimmed_key.into();
    }
    save_video_config(cfg)?;
    Ok(build_video_catalog())
}

/// Rimuove la chiave TMDB opzionale salvata in locale
#[tauri::command]
pub fn video_clear_tmdb_key() -> Result<VideoCatalogDto, String> {
    let mut cfg = get_video_config();
    cfg.tmdb_api_key.clear();
    save_video_config(cfg)?;
    Ok(build_video_catalog())
}

/// Sincronizza la cartella Video Google Drive (es. 'blastv') su thread dedicato senza bloccare la UI
#[tauri::command]
pub async fn video_sync_drive() -> Result<VideoCatalogDto, String> {
    tokio::task::spawn_blocking(sync_video_library)
        .await
        .map_err(|e| format!("Errore thread sincronizzazione video: {e}"))??;
    Ok(build_video_catalog())
}

/// Salva la posizione corrente di riproduzione per la riga "Continua a guardare"
#[tauri::command]
pub fn video_save_progress(uri: String, position_secs: f64, duration_secs: f64) -> Result<(), String> {
    if uri.trim().is_empty() || duration_secs <= 0.0 {
        return Ok(());
    }
    let ratio = position_secs / duration_secs;
    let prog = VideoProgress {
        uri,
        position_secs: position_secs.max(0.0),
        duration_secs,
        updated_at: now_unix_secs(),
        completed: ratio >= 0.92,
    };
    upsert_progress(prog)
}

/// Genera l'URL locale del reverse proxy HTTP 206 per lo streaming video
#[tauri::command]
pub fn video_get_stream_url(uri: String) -> String {
    let port = get_server_port();
    let encoded: String = url::form_urlencoded::byte_serialize(uri.as_bytes()).collect();
    format!("http://127.0.0.1:{port}/video?path={encoded}")
}

/// Genera l'URL locale del proxy sottotitoli (con conversione automatica .srt -> WebVTT)
#[tauri::command]
pub fn video_get_subtitle_url(uri: String) -> String {
    let port = get_server_port();
    let encoded: String = url::form_urlencoded::byte_serialize(uri.as_bytes()).collect();
    format!("http://127.0.0.1:{port}/subtitle?path={encoded}")
}
