// tv_profile_io.rs - Importazione/esportazione JSON di credenziali Google Drive e profili TV
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;

use crate::gdrive_store::{get_config, save_config};

/// Applica credenziali o profilo Drive completo da JSON (supporta profilo TV e client_secret Google)
pub fn import_config_from_json(raw: &str, folder_override: Option<&str>) -> Result<bool, String> {
    let val: Value = serde_json::from_str(raw).map_err(|e| format!("JSON non valido: {e}"))?;
    let root = val.get("installed").or_else(|| val.get("web")).unwrap_or(&val);
    let cid = root.get("client_id").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let csec = root.get("client_secret").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if cid.is_empty() {
        return Err("Campo 'client_id' mancante nel file JSON.".into());
    }

    let mut cfg = get_config();
    if cfg.client_id != cid {
        cfg.access_token = None;
        cfg.refresh_token = None;
        cfg.expires_at = 0;
    }
    cfg.client_id = cid;
    if !csec.is_empty() {
        cfg.client_secret = csec;
    }
    let json_folder = val.get("folder_query").and_then(|v| v.as_str()).unwrap_or("").trim();
    if !json_folder.is_empty() {
        cfg.folder_query = json_folder.to_string();
    }
    if let Some(ov) = folder_override {
        if !ov.trim().is_empty() {
            cfg.folder_query = ov.trim().to_string();
        }
    }
    if let Some(rt) = val.get("refresh_token").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        cfg.refresh_token = Some(rt.trim().to_string());
        cfg.access_token = None;
        cfg.expires_at = 0;
    }
    let has_refresh = cfg.refresh_token.is_some();
    save_config(cfg)?;
    Ok(has_refresh)
}

/// Decodifica eventuali default locali gitignored iniettati da `build.rs` al primo avvio su TV
pub fn apply_defaults_b64(b64: &str) -> Result<(), String> {
    let bytes = STANDARD.decode(b64.trim()).map_err(|e| e.to_string())?;
    let raw = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let _ = import_config_from_json(&raw, None)?;
    Ok(())
}

/// Serializza il profilo Drive corrente in JSON per trasferirlo da Mac/Smartphone alla TV via LAN
pub fn export_current_profile_json() -> Result<String, String> {
    let cfg = get_config();
    if cfg.client_id.trim().is_empty() {
        return Err("Configura prima Google Drive su questo dispositivo prima di esportare per la TV.".into());
    }
    let payload = serde_json::json!({
        "client_id": cfg.client_id,
        "client_secret": cfg.client_secret,
        "folder_query": cfg.folder_query,
        "refresh_token": cfg.refresh_token,
    });
    serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
}
