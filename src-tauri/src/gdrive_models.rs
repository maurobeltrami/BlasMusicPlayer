// gdrive_models.rs - Modelli dati (DTO e cache) per l'integrazione Google Drive API v3
use serde::{Deserialize, Serialize};

/// Configurazione BYOK (Bring Your Own Key) e token OAuth 2.0 salvati esclusivamente in locale.
/// Nessuno di questi dati viene mai committato nel repository GitHub.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GDriveConfig {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default = "default_folder_query")]
    pub folder_query: String,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_at: u64,
    #[serde(default)]
    pub data_saver: bool,
}

fn default_folder_query() -> String {
    "Music".to_string()
}

impl Default for GDriveConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            client_secret: String::new(),
            folder_query: default_folder_query(),
            access_token: None,
            refresh_token: None,
            expires_at: 0,
            data_saver: false,
        }
    }
}

/// Rappresentazione compatta di una sottocartella indicizzata su Google Drive
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GDriveFolder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
}

/// Rappresentazione compatta di un file audio o immagine di copertina su Google Drive
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GDriveFile {
    pub id: String,
    pub name: String,
    pub parent_id: String,
    pub mime_type: String,
    pub is_cover: bool,
    #[serde(default)]
    pub size_bytes: u64,
}

/// Indice locale della libreria musicale su Google Drive (navigazione istantanea su 3000+ brani)
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GDriveIndex {
    pub root_id: String,
    pub root_name: String,
    pub synced_at: u64,
    pub folders: Vec<GDriveFolder>,
    pub files: Vec<GDriveFile>,
}

/// Stato sintetico esposto all'interfaccia grafica (non espone mai token o client_secret al JS)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GDriveStatusDto {
    pub configured: bool,
    pub connected: bool,
    pub client_id: String,
    pub has_client_secret: bool,
    pub folder_query: String,
    pub root_name: Option<String>,
    pub tracks_count: usize,
    pub folders_count: usize,
    pub synced_at: u64,
    pub data_saver: bool,
    pub heavy_tracks_count: usize,
}
