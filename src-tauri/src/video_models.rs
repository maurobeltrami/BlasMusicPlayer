// video_models.rs - Modelli dati (DTO, configurazione e cache) per la sezione Cinema/Video di BlasMediaPlayer
use serde::{Deserialize, Serialize};

use crate::gdrive_models::GDriveFolder;

/// Configurazione locale della sezione Video (cartella radice Google Drive e chiave TMDB opzionale BYOK)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VideoConfig {
    #[serde(default = "default_video_folder")]
    pub video_folder_query: String,
    #[serde(default)]
    pub tmdb_api_key: String,
}

fn default_video_folder() -> String {
    "blastv".to_string()
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            video_folder_query: default_video_folder(),
            tmdb_api_key: String::new(),
        }
    }
}

/// Rappresentazione compatta di un file indicizzato dentro la cartella Video su Google Drive
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VideoDriveFile {
    pub id: String,
    pub name: String,
    pub parent_id: String,
    pub mime_type: String,
    /// Tipo logico del file: "video", "image" (poster/backdrop) oppure "subtitle" (.srt/.vtt)
    pub kind: String,
    #[serde(default)]
    pub size_bytes: u64,
}

/// Indice locale della libreria Video su Google Drive (separato dall'indice musicale per velocità)
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct VideoDriveIndex {
    pub root_id: String,
    pub root_name: String,
    pub synced_at: u64,
    pub folders: Vec<GDriveFolder>,
    pub files: Vec<VideoDriveFile>,
}

/// Metadati arricchiti opzionalmente tramite TMDB API v3 e salvati in cache locale permanente
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct TmdbMeta {
    pub title: String,
    pub year: Option<String>,
    pub genres: Vec<String>,
    pub overview: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub rating: Option<f32>,
}

/// Avanzamento di riproduzione salvato localmente per la riga "Continua a guardare"
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VideoProgress {
    pub uri: String,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub updated_at: u64,
    pub completed: bool,
}

/// Traccia sottotitoli associata a un file video (servita come WebVTT dal proxy locale)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SubtitleDto {
    pub label: String,
    pub lang: String,
    pub uri: String,
}

/// Singolo elemento video (Film, Episodio di Serie TV oppure Altro Video) esposto al frontend
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VideoItemDto {
    pub id: String,
    pub uri: String,
    pub title: String,
    pub year: Option<String>,
    /// Categoria: "movie", "episode" oppure "other"
    pub kind: String,
    pub genres: Vec<String>,
    pub overview: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub rating: Option<f32>,
    pub series_name: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub subtitles: Vec<SubtitleDto>,
    pub folder_path: String,
    pub size_bytes: u64,
    pub progress: Option<VideoProgress>,
}

/// Raggruppamento logico di una Serie TV con elenco stagioni ed episodi ordinati
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SeriesGroupDto {
    pub id: String,
    pub title: String,
    pub year: Option<String>,
    pub genres: Vec<String>,
    pub overview: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub rating: Option<f32>,
    pub seasons: Vec<u32>,
    pub episodes: Vec<VideoItemDto>,
}

/// Catalogo completo stile Netflix/Prime Video restituito dal backend Rust in < 2 ms
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VideoCatalogDto {
    pub connected: bool,
    pub root_name: Option<String>,
    pub video_folder_query: String,
    pub has_tmdb_key: bool,
    pub synced_at: u64,
    pub movies: Vec<VideoItemDto>,
    pub series: Vec<SeriesGroupDto>,
    pub others: Vec<VideoItemDto>,
    pub continue_watching: Vec<VideoItemDto>,
    pub genres: Vec<String>,
}
