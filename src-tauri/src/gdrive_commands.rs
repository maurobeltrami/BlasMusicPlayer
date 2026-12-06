// gdrive_commands.rs - Comandi IPC Tauri per configurazione BYOK, login OAuth e sincronizzazione Drive
use serde::Serialize;

use crate::gdrive_auth::{start_oauth_session, take_last_auth_error};
use crate::gdrive_nav::get_nav_info;
use crate::gdrive_store::{build_status, get_config, save_config, save_index, GDriveStatusDto};
use crate::gdrive_sync::sync_drive_library;

/// Risposta del comando `gdrive_start_login` con l'URL OAuth da aprire sul browser di sistema
#[derive(Serialize)]
pub struct GDriveLoginResp {
    pub auth_url: String,
    pub opened_native: bool,
}

/// Risposta dello stato di autenticazione (usata anche durante il polling del callback OAuth)
#[derive(Serialize)]
pub struct GDrivePollResp {
    pub status: GDriveStatusDto,
    pub last_error: Option<String>,
}

/// Informazioni di navigazione leggibili per un URI `gdrive://...`
#[derive(Serialize)]
pub struct GDriveNavInfoDto {
    pub breadcrumb: String,
    pub parent_path: Option<String>,
}

/// Apre un URL nel browser predefinito del sistema operativo sui sistemi Desktop
fn open_browser_desktop(url: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("open").arg(url).spawn().is_ok();
    }
    #[cfg(target_os = "windows")]
    {
        return std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn().is_ok();
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        return std::process::Command::new("xdg-open").arg(url).spawn().is_ok();
    }
    #[cfg(target_os = "android")]
    {
        let _ = url;
        false
    }
}

/// Restituisce lo stato attuale del collegamento Google Drive e l'eventuale ultimo errore OAuth
#[tauri::command]
pub fn gdrive_get_status() -> GDrivePollResp {
    GDrivePollResp {
        status: build_status(),
        last_error: take_last_auth_error(),
    }
}

/// Salva in locale le credenziali BYOK dell'utente (Client ID, Client Secret e cartella Musica)
#[tauri::command]
pub fn gdrive_save_config(
    client_id: String,
    client_secret: String,
    folder_query: String,
) -> Result<GDriveStatusDto, String> {
    let mut cfg = get_config();
    let new_id = client_id.trim().to_string();
    let new_secret = client_secret.trim().to_string();
    let new_folder = folder_query.trim().to_string();

    // Se l'utente cambia Client ID, azzeriamo i vecchi token per sicurezza
    if cfg.client_id != new_id {
        cfg.access_token = None;
        cfg.refresh_token = None;
        cfg.expires_at = 0;
    }
    cfg.client_id = new_id;
    // Mantiene il secret esistente se il campo viene lasciato vuoto durante una modifica della cartella
    if !new_secret.is_empty() {
        cfg.client_secret = new_secret;
    }
    cfg.folder_query = if new_folder.is_empty() { "Music".to_string() } else { new_folder };

    save_config(cfg)?;
    Ok(build_status())
}

/// Avvia il flusso OAuth 2.0 + PKCE e apre il browser esterno per il consenso utente
#[tauri::command]
pub fn gdrive_start_login() -> Result<GDriveLoginResp, String> {
    let auth_url = start_oauth_session()?;
    let opened_native = open_browser_desktop(&auth_url);
    Ok(GDriveLoginResp { auth_url, opened_native })
}

/// Esegue la sincronizzazione massiva della cartella musicale su thread dedicato (non blocca la UI)
#[tauri::command]
pub async fn gdrive_sync_library() -> Result<GDriveStatusDto, String> {
    tokio::task::spawn_blocking(|| -> Result<(), String> {
        let idx = sync_drive_library()?;
        let _ = crate::gdrive_playlists::sync_cloud_playlists(&idx);
        Ok(())
    })
        .await
        .map_err(|e| format!("Errore thread sincronizzazione: {e}"))??;
    Ok(build_status())
}

/// Restituisce le playlist Cloud sincronizzate da `music/_playlists/*.json` su Google Drive
#[tauri::command]
pub fn gdrive_get_cloud_playlists() -> Vec<crate::gdrive_playlists::CloudPlaylistDto> {
    crate::gdrive_playlists::get_cloud_playlists()
}

/// Scollega Google Drive rimuovendo token OAuth e cache locale (opzionalmente anche Client ID/Secret)
#[tauri::command]
pub fn gdrive_disconnect(clear_credentials: bool) -> Result<GDriveStatusDto, String> {
    let mut cfg = get_config();
    cfg.access_token = None;
    cfg.refresh_token = None;
    cfg.expires_at = 0;
    if clear_credentials {
        cfg.client_id.clear();
        cfg.client_secret.clear();
    }
    save_config(cfg)?;
    save_index(None)?;
    Ok(build_status())
}

/// Restituisce breadcrumb leggibile e percorso padre per la navigazione `gdrive://...`
#[tauri::command]
pub fn gdrive_get_nav_info(dir_path: String) -> GDriveNavInfoDto {
    let (breadcrumb, parent_path) = get_nav_info(&dir_path);
    GDriveNavInfoDto { breadcrumb, parent_path }
}

/// Attiva o disattiva la modalità Risparmio Dati (salta file pesanti > 20 MB o FLAC/WAV)
#[tauri::command]
pub fn gdrive_set_data_saver(enabled: bool) -> Result<GDriveStatusDto, String> {
    let mut cfg = get_config();
    cfg.data_saver = enabled;
    save_config(cfg)?;
    Ok(build_status())
}
