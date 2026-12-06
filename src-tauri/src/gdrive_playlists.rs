// gdrive_playlists.rs - Sincronizzazione e cache locale delle playlist Cloud in music/_playlists/*.json
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::RwLock;

use crate::gdrive_auth::get_valid_access_token;
use crate::gdrive_nav::{extract_file_id, is_heavy_file};
use crate::gdrive_store::{get_config, get_config_dir, get_index, GDriveFile, GDriveFolder, GDriveIndex};

const FILES_API: &str = "https://www.googleapis.com/drive/v3/files";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CloudPlaylistTrack {
    pub title: String,
    pub artist: String,
    #[serde(default)] pub album: String,
    pub path: String,
    #[serde(default)] pub cover: Option<String>,
    #[serde(default)] pub size_bytes: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CloudPlaylistDto {
    pub id: String,
    pub name: String,
    pub source: String,
    pub tracks: Vec<CloudPlaylistTrack>,
}

#[derive(Deserialize)] struct PlFileList { #[serde(default)] files: Vec<PlFileItem> }
#[derive(Deserialize)] struct PlFileItem { id: String, name: String }

static CLOUD_CACHE: Lazy<RwLock<Option<Vec<CloudPlaylistDto>>>> = Lazy::new(|| RwLock::new(None));

/// Costruisce mappa percorso relativo (`artista/album/file.mp3`) -> file Drive per playlist legacy
fn build_rel_path_map(idx: &GDriveIndex) -> HashMap<String, (&GDriveFile, Option<String>)> {
    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut covers: HashMap<&str, String> = HashMap::new();
    for f in idx.files.iter().filter(|f| f.is_cover) {
        covers.entry(f.parent_id.as_str()).or_insert_with(|| format!("gdrive://cover/{}/{}", f.id, f.name));
    }
    let mut out = HashMap::new();
    for f in idx.files.iter().filter(|f| !f.is_cover) {
        let (mut parts, mut cur, mut depth) = (vec![f.name.as_str()], Some(f.parent_id.as_str()), 0);
        while let Some(cid) = cur {
            if cid == idx.root_id || depth > 16 { break; }
            match fmap.get(cid) {
                Some(folder) => { parts.push(folder.name.as_str()); cur = folder.parent_id.as_deref(); }
                None => break,
            }
            depth += 1;
        }
        parts.reverse();
        out.insert(parts.join("/").to_lowercase(), (f, covers.get(f.parent_id.as_str()).cloned()));
    }
    out
}

/// Converte un file JSON di playlist (formato ricco o percorsi relativi legacy) in `CloudPlaylistDto`
fn parse_playlist_json(file_id: &str, file_name: &str, raw: &str, idx: &GDriveIndex, rel_map: &HashMap<String, (&GDriveFile, Option<String>)>) -> Option<CloudPlaylistDto> {
    let val: Value = serde_json::from_str(raw).ok()?;
    let fallback = file_name.strip_suffix(".json").unwrap_or(file_name);
    let name = val.get("name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).unwrap_or(fallback).to_string();
    let by_id: HashMap<&str, &GDriveFile> = idx.files.iter().filter(|f| !f.is_cover).map(|f| (f.id.as_str(), f)).collect();
    let mut tracks = Vec::new();
    for item in val.get("tracks")?.as_array()? {
        if let Some(obj) = item.as_object() {
            let path = obj.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if path.is_empty() { continue; }
            let size_bytes = extract_file_id(&path).and_then(|id| by_id.get(id)).map(|f| f.size_bytes).unwrap_or(0);
            tracks.push(CloudPlaylistTrack {
                title: obj.get("title").and_then(|v| v.as_str()).unwrap_or("Brano").to_string(),
                artist: obj.get("artist").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                album: obj.get("album").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                path, cover: obj.get("cover").and_then(|v| v.as_str()).map(|s| s.to_string()), size_bytes,
            });
        } else if let Some(rel) = item.as_str() {
            if let Some((f, cov)) = rel_map.get(&rel.trim().to_lowercase()) {
                let stem = f.name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&f.name);
                tracks.push(CloudPlaylistTrack {
                    title: stem.to_string(), artist: rel.split('/').next().unwrap_or("").to_string(),
                    album: String::new(), path: format!("gdrive://file/{}/{}", f.id, f.name),
                    cover: cov.clone(), size_bytes: f.size_bytes,
                });
            }
        }
    }
    if tracks.is_empty() { None } else { Some(CloudPlaylistDto { id: format!("gdrive_pl_{file_id}"), name, source: "gdrive".into(), tracks }) }
}

/// Scarica tutte le playlist JSON presenti in `music/_playlists` su Google Drive e le salva in cache
pub fn sync_cloud_playlists(idx: &GDriveIndex) -> Result<Vec<CloudPlaylistDto>, String> {
    let pl_folder = idx.folders.iter().find(|f| {
        f.parent_id.as_deref() == Some(idx.root_id.as_str())
            && (f.name.eq_ignore_ascii_case("_playlists") || f.name.eq_ignore_ascii_case("playlists"))
    });
    let Some(folder) = pl_folder else { save_cached(Vec::new()); return Ok(Vec::new()); };
    let token = get_valid_access_token()?;
    let client = reqwest::blocking::Client::new();
    let q = format!("'{}' in parents and trashed = false and name contains '.json'", folder.id);
    let resp = client.get(FILES_API).bearer_auth(&token)
        .query(&[("q", q.as_str()), ("pageSize", "100"), ("fields", "files(id,name)"), ("supportsAllDrives", "true"), ("includeItemsFromAllDrives", "true")])
        .send().map_err(|e| format!("Errore lista playlist Drive: {e}"))?;
    let list: PlFileList = resp.json().map_err(|e| format!("JSON lista playlist non valido: {e}"))?;
    let rel_map = build_rel_path_map(idx);
    let mut playlists = Vec::new();
    for item in list.files {
        let url = format!("{FILES_API}/{}?alt=media&supportsAllDrives=true", item.id);
        if let Ok(r) = client.get(&url).bearer_auth(&token).send() {
            if r.status().is_success() {
                if let Ok(raw) = r.text() {
                    if let Some(pl) = parse_playlist_json(&item.id, &item.name, &raw, idx, &rel_map) { playlists.push(pl); }
                }
            }
        }
    }
    playlists.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    save_cached(playlists.clone());
    Ok(playlists)
}

fn save_cached(list: Vec<CloudPlaylistDto>) {
    if let Ok(mut w) = CLOUD_CACHE.write() { *w = Some(list.clone()); }
    if let Some(dir) = get_config_dir() {
        if let Ok(json) = serde_json::to_string(&list) { let _ = fs::write(dir.join("gdrive_playlists.json"), json); }
    }
}

/// Restituisce le playlist Cloud dalla cache applicando il filtro Risparmio Dati se attivo
pub fn get_cloud_playlists() -> Vec<CloudPlaylistDto> {
    let loaded = CLOUD_CACHE.read().ok().and_then(|r| r.clone()).unwrap_or_else(|| {
        let from_disk = get_config_dir().and_then(|d| fs::read_to_string(d.join("gdrive_playlists.json")).ok())
            .and_then(|s| serde_json::from_str::<Vec<CloudPlaylistDto>>(&s).ok()).unwrap_or_default();
        if let Ok(mut w) = CLOUD_CACHE.write() { *w = Some(from_disk.clone()); }
        from_disk
    });
    if !get_config().data_saver { return loaded; }
    let idx = get_index();
    let heavy_ids: HashSet<&str> = idx.as_ref().map(|i| i.files.iter().filter(|f| is_heavy_file(f)).map(|f| f.id.as_str()).collect()).unwrap_or_default();
    loaded.into_iter().map(|mut p| {
        p.tracks.retain(|t| extract_file_id(&t.path).map(|id| !heavy_ids.contains(id)).unwrap_or(true));
        p
    }).filter(|p| !p.tracks.is_empty()).collect()
}
