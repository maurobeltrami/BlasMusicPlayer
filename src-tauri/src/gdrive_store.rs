// gdrive_store.rs - Persistenza locale sicura (BYOK) in app_config_dir e cache RAM Google Drive
use once_cell::sync::{Lazy, OnceCell};
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::Manager;

pub use crate::gdrive_models::*;

static CONFIG_DIR: OnceCell<PathBuf> = OnceCell::new();
static CONFIG_CACHE: Lazy<RwLock<GDriveConfig>> = Lazy::new(|| RwLock::new(GDriveConfig::default()));
static INDEX_CACHE: Lazy<RwLock<Option<GDriveIndex>>> = Lazy::new(|| RwLock::new(None));

/// Restituisce il timestamp Unix corrente in secondi
pub fn now_unix_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Inizializza la cartella configurazione nativa Tauri e carica in RAM config e indice salvati
pub fn init_store(app: &tauri::AppHandle) {
    let Ok(dir) = app.path().app_config_dir() else { return; };
    let _ = fs::create_dir_all(&dir);
    let _ = CONFIG_DIR.set(dir.clone());
    if let Ok(raw) = fs::read_to_string(dir.join("gdrive_config.json")) {
        if let Ok(cfg) = serde_json::from_str::<GDriveConfig>(&raw) {
            if let Ok(mut w) = CONFIG_CACHE.write() { *w = cfg; }
        }
    }
    // Se sul dispositivo non ci sono ancora credenziali, applica eventuali default locali gitignored
    if get_config().client_id.trim().is_empty() {
        if let Some(b64) = option_env!("BLAS_GDRIVE_DEFAULTS_B64") {
            let _ = crate::tv_profile_io::apply_defaults_b64(b64);
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("gdrive_index.json")) {
        if let Ok(idx) = serde_json::from_str::<GDriveIndex>(&raw) {
            if let Ok(mut w) = INDEX_CACHE.write() { *w = Some(idx); }
        }
    }
}

/// Restituisce la directory di configurazione nativa (per file cache/playlist fuori dal repo)
pub fn get_config_dir() -> Option<PathBuf> {
    CONFIG_DIR.get().cloned()
}

/// Legge la configurazione OAuth corrente dalla cache in RAM
pub fn get_config() -> GDriveConfig {
    CONFIG_CACHE.read().map(|r| r.clone()).unwrap_or_default()
}

/// Aggiorna la configurazione in RAM e la persiste su `gdrive_config.json` (fuori dal repo)
pub fn save_config(cfg: GDriveConfig) -> Result<(), String> {
    if let Ok(mut w) = CONFIG_CACHE.write() { *w = cfg.clone(); }
    if let Some(dir) = CONFIG_DIR.get() {
        let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
        fs::write(dir.join("gdrive_config.json"), json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Legge l'indice locale della libreria Drive dalla RAM
pub fn get_index() -> Option<GDriveIndex> {
    INDEX_CACHE.read().ok().and_then(|r| r.clone())
}

/// Salva o rimuove l'indice locale della libreria Drive in RAM e su `gdrive_index.json`
pub fn save_index(index: Option<GDriveIndex>) -> Result<(), String> {
    if let Ok(mut w) = INDEX_CACHE.write() { *w = index.clone(); }
    if let Some(dir) = CONFIG_DIR.get() {
        let path = dir.join("gdrive_index.json");
        match index {
            Some(idx) => {
                let json = serde_json::to_string(&idx).map_err(|e| e.to_string())?;
                fs::write(path, json).map_err(|e| e.to_string())?;
            }
            None => { let _ = fs::remove_file(path); }
        }
    }
    Ok(())
}

/// Costruisce il DTO di stato sicuro per il frontend (escludendo access/refresh token e secret)
pub fn build_status() -> GDriveStatusDto {
    let cfg = get_config();
    let idx = get_index();
    let tracks_count = idx.as_ref().map(|i| i.files.iter().filter(|f| !f.is_cover).count()).unwrap_or(0);
    let heavy_tracks_count = idx.as_ref().map(|i| i.files.iter().filter(|f| crate::gdrive_nav::is_heavy_file(f)).count()).unwrap_or(0);
    GDriveStatusDto {
        configured: !cfg.client_id.trim().is_empty(),
        connected: cfg.refresh_token.is_some() || cfg.access_token.is_some(),
        client_id: cfg.client_id,
        has_client_secret: !cfg.client_secret.trim().is_empty(),
        folder_query: if cfg.folder_query.trim().is_empty() { "Music".into() } else { cfg.folder_query },
        root_name: idx.as_ref().map(|i| i.root_name.clone()),
        tracks_count,
        folders_count: idx.as_ref().map(|i| i.folders.len()).unwrap_or(0),
        synced_at: idx.as_ref().map(|i| i.synced_at).unwrap_or(0),
        data_saver: cfg.data_saver,
        heavy_tracks_count,
    }
}
