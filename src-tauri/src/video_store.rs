// video_store.rs - Persistenza locale-first (config, indice Drive Video, progresso visione e cache TMDB)
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::fs;
use std::sync::RwLock;

use crate::gdrive_store::get_config_dir;
use crate::video_models::{TmdbMeta, VideoConfig, VideoDriveIndex, VideoProgress};

static VIDEO_CFG: Lazy<RwLock<VideoConfig>> = Lazy::new(|| RwLock::new(VideoConfig::default()));
static VIDEO_IDX: Lazy<RwLock<Option<VideoDriveIndex>>> = Lazy::new(|| RwLock::new(None));
static VIDEO_PROG: Lazy<RwLock<HashMap<String, VideoProgress>>> = Lazy::new(|| RwLock::new(HashMap::new()));
static TMDB_CACHE: Lazy<RwLock<HashMap<String, TmdbMeta>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// Carica in RAM tutti i file JSON della sezione Video dalla directory nativa Tauri all'avvio
pub fn init_video_store() {
    let Some(dir) = get_config_dir() else { return; };
    if let Ok(raw) = fs::read_to_string(dir.join("video_config.json")) {
        if let Ok(cfg) = serde_json::from_str::<VideoConfig>(&raw) {
            if let Ok(mut w) = VIDEO_CFG.write() { *w = cfg; }
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("video_index.json")) {
        if let Ok(idx) = serde_json::from_str::<VideoDriveIndex>(&raw) {
            if let Ok(mut w) = VIDEO_IDX.write() { *w = Some(idx); }
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("video_progress.json")) {
        if let Ok(map) = serde_json::from_str::<HashMap<String, VideoProgress>>(&raw) {
            if let Ok(mut w) = VIDEO_PROG.write() { *w = map; }
        }
    }
    if let Ok(raw) = fs::read_to_string(dir.join("video_tmdb_cache.json")) {
        if let Ok(map) = serde_json::from_str::<HashMap<String, TmdbMeta>>(&raw) {
            if let Ok(mut w) = TMDB_CACHE.write() { *w = map; }
        }
    }
}

/// Legge la configurazione Video corrente dalla cache RAM
pub fn get_video_config() -> VideoConfig {
    VIDEO_CFG.read().map(|r| r.clone()).unwrap_or_default()
}

/// Salva la configurazione Video (cartella Drive e chiave TMDB) in RAM e su disco
pub fn save_video_config(cfg: VideoConfig) -> Result<(), String> {
    if let Ok(mut w) = VIDEO_CFG.write() { *w = cfg.clone(); }
    if let Some(dir) = get_config_dir() {
        let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
        fs::write(dir.join("video_config.json"), json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Legge l'indice locale della libreria Video Google Drive
pub fn get_video_index() -> Option<VideoDriveIndex> {
    VIDEO_IDX.read().ok().and_then(|r| r.clone())
}

/// Salva o cancella l'indice locale della libreria Video Google Drive
pub fn save_video_index(index: Option<VideoDriveIndex>) -> Result<(), String> {
    if let Ok(mut w) = VIDEO_IDX.write() { *w = index.clone(); }
    if let Some(dir) = get_config_dir() {
        let path = dir.join("video_index.json");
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

/// Restituisce la mappa completa degli avanzamenti "Continua a guardare"
pub fn get_all_progress() -> HashMap<String, VideoProgress> {
    VIDEO_PROG.read().map(|r| r.clone()).unwrap_or_default()
}

/// Aggiorna e persiste la posizione di visione di un singolo video
pub fn upsert_progress(prog: VideoProgress) -> Result<(), String> {
    let snapshot = {
        let mut w = VIDEO_PROG.write().map_err(|_| "Lock progresso non disponibile")?;
        w.insert(prog.uri.clone(), prog);
        w.clone()
    };
    if let Some(dir) = get_config_dir() {
        let json = serde_json::to_string(&snapshot).map_err(|e| e.to_string())?;
        fs::write(dir.join("video_progress.json"), json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Restituisce la cache locale dei metadati TMDB (chiave: "movie:titolo" o "tv:titolo")
pub fn get_tmdb_cache() -> HashMap<String, TmdbMeta> {
    TMDB_CACHE.read().map(|r| r.clone()).unwrap_or_default()
}

/// Aggiorna e persiste la cache locale TMDB su `video_tmdb_cache.json`
pub fn save_tmdb_cache(map: HashMap<String, TmdbMeta>) -> Result<(), String> {
    if let Ok(mut w) = TMDB_CACHE.write() { *w = map.clone(); }
    if let Some(dir) = get_config_dir() {
        let json = serde_json::to_string(&map).map_err(|e| e.to_string())?;
        fs::write(dir.join("video_tmdb_cache.json"), json).map_err(|e| e.to_string())?;
    }
    Ok(())
}
