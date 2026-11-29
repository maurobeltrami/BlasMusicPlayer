// gdrive_nav.rs - Navigazione istantanea dell'indice Google Drive tramite URI virtuali gdrive://
use std::collections::{HashMap, HashSet};

use crate::dto::{FileItemDto, TrackDto};
use crate::gdrive_store::{get_config, get_index, GDriveFile, GDriveFolder, GDriveIndex};
use crate::metadata::parse_artist_title;

pub const GDRIVE_PREFIX: &str = "gdrive://";
pub const GDRIVE_ROOT_URI: &str = "gdrive://root";
pub const DATA_SAVER_MAX_BYTES: u64 = 20 * 1024 * 1024; // 20 MB

/// Determina se un file audio è pesante (> 20 MB oppure formato lossless FLAC/WAV)
pub fn is_heavy_file(f: &GDriveFile) -> bool {
    if f.is_cover { return false; }
    if f.size_bytes > DATA_SAVER_MAX_BYTES { return true; }
    let ext = f.name.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(ext.as_str(), "flac" | "wav")
}

/// Verifica se un percorso appartiene allo schema virtuale Google Drive
pub fn is_gdrive_path(path: &str) -> bool { path.starts_with(GDRIVE_PREFIX) }

/// Estrae l'ID Google Drive da un URI `gdrive://file/<id>/<name>` o `gdrive://cover/<id>/<name>`
pub fn extract_file_id(uri: &str) -> Option<&str> {
    let rest = uri.strip_prefix("gdrive://file/").or_else(|| uri.strip_prefix("gdrive://cover/"))?;
    rest.split('/').next().filter(|s| !s.is_empty())
}

/// Risolve l'ID cartella effettivo da `gdrive://root` o `gdrive://folder/<id>`
fn resolve_folder_id<'a>(uri: &'a str, idx: &'a GDriveIndex) -> &'a str {
    if uri == GDRIVE_ROOT_URI || uri == GDRIVE_PREFIX { return &idx.root_id; }
    uri.strip_prefix("gdrive://folder/").unwrap_or(&idx.root_id)
}

/// Costruisce la mappa `folder_id -> cover_uri` per associare le copertine ai brani della cartella
fn build_cover_map(idx: &GDriveIndex) -> HashMap<&str, String> {
    let mut map = HashMap::new();
    for f in &idx.files {
        if f.is_cover && !map.contains_key(f.parent_id.as_str()) {
            map.insert(f.parent_id.as_str(), format!("gdrive://cover/{}/{}", f.id, f.name));
        }
    }
    map
}

/// Ricava titolo, artista e album da nome file e gerarchia cartelle su Google Drive
fn derive_meta(file: &GDriveFile, idx: &GDriveIndex, fmap: &HashMap<&str, &GDriveFolder>) -> (String, Option<String>, Option<String>) {
    let stem = file.name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&file.name).to_string();
    let parent = fmap.get(file.parent_id.as_str()).copied();
    let album = parent.map(|p| p.name.clone());
    let grandparent = parent.and_then(|p| p.parent_id.as_deref()).and_then(|gid| fmap.get(gid).copied()).map(|g| g.name.clone());
    if let Some((artist, title)) = parse_artist_title(&stem) { return (title, Some(artist), album); }
    let artist = grandparent.or_else(|| if file.parent_id != idx.root_id { album.clone() } else { None });
    (stem, artist, album)
}

/// Restituisce sottocartelle e brani audio di una cartella Drive leggendo dalla cache RAM (< 1 ms)
pub fn scan_gdrive_directory(dir_path: &str) -> Vec<FileItemDto> {
    let Some(idx) = get_index() else { return Vec::new(); };
    let target_id = resolve_folder_id(dir_path, &idx);
    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let covers = build_cover_map(&idx);
    let saver = get_config().data_saver;
    let mut items = Vec::new();

    for f in &idx.folders {
        if f.parent_id.as_deref() == Some(target_id) {
            items.push(FileItemDto {
                name: f.name.clone(), title: None, artist: None, album: None,
                path: format!("gdrive://folder/{}", f.id), is_dir: true, cover: None,
            });
        }
    }
    for f in &idx.files {
        if !f.is_cover && f.parent_id == target_id && !(saver && is_heavy_file(f)) {
            let (title, artist, album) = derive_meta(f, &idx, &fmap);
            items.push(FileItemDto {
                name: f.name.clone(), title: Some(title), artist, album,
                path: format!("gdrive://file/{}/{}", f.id, f.name),
                is_dir: false, cover: covers.get(f.parent_id.as_str()).cloned(),
            });
        }
    }
    items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    items
}

/// Restituisce tutti i brani audio discendenti da una cartella Drive (Play, Artisti, Album, Ricerca)
pub fn scan_gdrive_recursive(dir_path: &str) -> Vec<TrackDto> {
    let Some(idx) = get_index() else { return Vec::new(); };
    let start_id = resolve_folder_id(dir_path, &idx);
    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let covers = build_cover_map(&idx);
    let (mut allowed, mut queue) = (HashSet::from([start_id]), vec![start_id]);
    while let Some(curr) = queue.pop() {
        for f in &idx.folders {
            if f.parent_id.as_deref() == Some(curr) && allowed.insert(f.id.as_str()) { queue.push(f.id.as_str()); }
        }
    }
    let saver = get_config().data_saver;
    let mut tracks: Vec<TrackDto> = idx.files.iter()
        .filter(|f| !f.is_cover && allowed.contains(f.parent_id.as_str()) && !(saver && is_heavy_file(f)))
        .map(|f| {
            let (title, artist, album) = derive_meta(f, &idx, &fmap);
            TrackDto {
                title, artist, album,
                path: format!("gdrive://file/{}/{}", f.id, f.name),
                extension: f.name.rsplit('.').next().unwrap_or("mp3").to_lowercase(),
                cover: covers.get(f.parent_id.as_str()).cloned(),
            }
        })
        .collect();
    tracks.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    tracks
}

/// Calcola breadcrumb leggibile e URI della cartella padre per il pulsante "Su"
pub fn get_nav_info(dir_path: &str) -> (String, Option<String>) {
    let Some(idx) = get_index() else { return ("Google Drive".into(), None); };
    let curr_id = resolve_folder_id(dir_path, &idx);
    if curr_id == idx.root_id { return (format!("Google Drive / {}", idx.root_name), None); }
    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let parent_uri = fmap.get(curr_id).and_then(|f| f.parent_id.as_deref()).map(|pid| {
        if pid == idx.root_id { GDRIVE_ROOT_URI.to_string() } else { format!("gdrive://folder/{pid}") }
    });
    let (mut parts, mut cursor, mut depth) = (Vec::new(), Some(curr_id), 0);
    while let Some(cid) = cursor {
        if cid == idx.root_id || depth > 32 { break; }
        match fmap.get(cid) {
            Some(f) => { parts.push(f.name.clone()); cursor = f.parent_id.as_deref(); }
            None => break,
        }
        depth += 1;
    }
    parts.reverse();
    let crumb = if parts.is_empty() { format!("Google Drive / {}", idx.root_name) } else { format!("Google Drive / {} / {}", idx.root_name, parts.join(" / ")) };
    (crumb, parent_uri)
}

/// Verifica se un brano `gdrive://file/...` esiste nell'indice locale (per il validatore playlist)
pub fn file_exists_in_index(uri: &str) -> bool {
    let Some(file_id) = extract_file_id(uri) else { return false; };
    match get_index() {
        Some(idx) => idx.files.iter().any(|f| !f.is_cover && f.id == file_id),
        None => crate::gdrive_store::get_config().refresh_token.is_some(),
    }
}
