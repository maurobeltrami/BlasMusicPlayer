// tv_commands.rs - Comandi IPC Tauri per il setup Google Drive su Android TV (LAN QR + Profilo JSON)
use crate::gdrive_store::{build_status, GDriveStatusDto};
use crate::tv_lan_setup::{get_lan_setup_status, start_lan_setup, stop_lan_setup, LanSetupInfo};
use crate::tv_profile_io::{export_current_profile_json, import_config_from_json};

/// Avvia il server HTTP LAN temporaneo con PIN a 4 cifre e restituisce URL e PIN da mostrare sulla TV
#[tauri::command]
pub fn tv_start_lan_setup() -> Result<LanSetupInfo, String> {
    start_lan_setup()
}

/// Arresta il server HTTP LAN temporaneo chiudendo immediatamente la porta sulla rete locale
#[tauri::command]
pub fn tv_stop_lan_setup() {
    stop_lan_setup();
}

/// Restituisce lo stato attuale del server LAN e l'eventuale ultimo messaggio inviato dal telefono
#[tauri::command]
pub fn tv_get_lan_setup_status() -> LanSetupInfo {
    get_lan_setup_status()
}

/// Esporta il profilo Google Drive corrente (incluso refresh_token) in JSON locale da inviare alla TV
#[tauri::command]
pub fn tv_export_drive_profile() -> Result<String, String> {
    export_current_profile_json()
}

/// Importa direttamente una stringa JSON (profilo TV o client_secret_*.json) e restituisce lo stato Drive
#[tauri::command]
pub fn tv_import_drive_json(raw_json: String) -> Result<GDriveStatusDto, String> {
    let _ = import_config_from_json(&raw_json, None)?;
    Ok(build_status())
}
