// video_sync.rs - Indicizzazione massiva paginata della cartella Video (es. 'blastv') su Google Drive
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

use crate::gdrive_auth::get_valid_access_token;
use crate::gdrive_models::GDriveFolder;
use crate::gdrive_store::now_unix_secs;
use crate::gdrive_sync::parse_folder_target;
use crate::video_models::{VideoDriveFile, VideoDriveIndex};
use crate::video_store::{get_video_config, save_video_index};

const FILES_API: &str = "https://www.googleapis.com/drive/v3/files";

#[derive(Deserialize)]
struct DriveListResp {
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
    #[serde(default)]
    files: Vec<DriveRawItem>,
}

#[derive(Deserialize)]
struct DriveRawItem {
    id: String,
    name: String,
    #[serde(rename = "mimeType")]
    mime_type: String,
    #[serde(default)]
    parents: Vec<String>,
    #[serde(default)]
    size: Option<String>,
}

/// Verifica se l'estensione del file corrisponde a un formato video o sottotitolo supportato
pub fn is_video_ext(ext: &str) -> bool { matches!(ext.to_lowercase().as_str(), "mp4" | "m4v" | "webm" | "mkv" | "mov" | "avi" | "ogv") }
fn is_subtitle_ext(ext: &str) -> bool { matches!(ext.to_lowercase().as_str(), "srt" | "vtt") }

/// Esegue una query paginata su Google Drive API v3 (1000 elementi per pagina)
fn list_all_matching(client: &reqwest::blocking::Client, token: &str, query: &str) -> Result<Vec<DriveRawItem>, String> {
    let mut all = Vec::new();
    let mut page_token: Option<String> = None;
    loop {
        let mut req = client.get(FILES_API).bearer_auth(token).query(&[
            ("q", query),
            ("pageSize", "1000"),
            ("spaces", "drive"),
            ("supportsAllDrives", "true"),
            ("includeItemsFromAllDrives", "true"),
            ("fields", "nextPageToken,files(id,name,mimeType,parents,size)"),
        ]);
        if let Some(ref pt) = page_token {
            req = req.query(&[("pageToken", pt.as_str())]);
        }
        let resp = req.send().map_err(|e| format!("Errore rete Google Drive: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Errore API Google Drive ({}): {}", resp.status(), resp.text().unwrap_or_default()));
        }
        let parsed: DriveListResp = resp.json().map_err(|e| format!("JSON Drive non valido: {e}"))?;
        all.extend(parsed.files);
        match parsed.next_page_token {
            Some(next) if !next.is_empty() => page_token = Some(next),
            _ => break,
        }
    }
    Ok(all)
}

/// Visita BFS in RAM per raccogliere tutti gli ID cartelle discendenti dalla cartella Video radice
fn collect_subtree(root_id: &str, all_folders: &[DriveRawItem]) -> HashSet<String> {
    let mut by_parent: HashMap<&str, Vec<&str>> = HashMap::new();
    for f in all_folders {
        for p in &f.parents {
            by_parent.entry(p.as_str()).or_default().push(f.id.as_str());
        }
    }
    let mut visited = HashSet::from([root_id.to_string()]);
    let mut queue = vec![root_id];
    while let Some(curr) = queue.pop() {
        if let Some(children) = by_parent.get(curr) {
            for &child in children {
                if visited.insert(child.to_string()) { queue.push(child); }
            }
        }
    }
    visited
}

/// Sincronizza la cartella Video configurata (default 'blastv') su Google Drive e aggiorna la cache TMDB
pub fn sync_video_library() -> Result<VideoDriveIndex, String> {
    let token = get_valid_access_token()?;
    let cfg = get_video_config();
    let folder_query = if cfg.video_folder_query.trim().is_empty() { "blastv" } else { cfg.video_folder_query.trim() };
    let (explicit_id, target_name) = parse_folder_target(folder_query);
    let client = reqwest::blocking::Client::new();

    // 1. Trova la cartella radice Video (es. 'blastv') e tutto il suo sottoalbero
    let raw_folders = list_all_matching(&client, &token, "mimeType = 'application/vnd.google-apps.folder' and trashed = false")?;
    let root = if let Some(ref fid) = explicit_id {
        raw_folders.iter().find(|f| f.id == *fid)
    } else {
        raw_folders.iter().find(|f| f.name.eq_ignore_ascii_case(&target_name))
    }
    .ok_or_else(|| format!("Cartella Video '{}' non trovata su Google Drive. Verifica nome o link.", target_name))?;

    let root_id = root.id.clone();
    let root_name = root.name.clone();
    let subtree = collect_subtree(&root_id, &raw_folders);

    let folders: Vec<GDriveFolder> = raw_folders.iter()
        .filter(|f| f.id != root_id && subtree.contains(&f.id))
        .map(|f| GDriveFolder { id: f.id.clone(), name: f.name.clone(), parent_id: f.parents.first().cloned() })
        .collect();

    // 2. Scarica i file video presenti su Drive e filtra per sottoalbero
    let vid_q = "trashed = false and (mimeType contains 'video/' or name contains '.mp4' or name contains '.mkv' or name contains '.webm' or name contains '.m4v' or name contains '.mov')";
    let mut files: Vec<VideoDriveFile> = list_all_matching(&client, &token, vid_q)?
        .into_iter()
        .filter_map(|f| {
            let parent = f.parents.into_iter().find(|p| subtree.contains(p))?;
            let ext = f.name.rsplit('.').next().unwrap_or("");
            if !is_video_ext(ext) && !f.mime_type.starts_with("video/") { return None; }
            let size_bytes = f.size.as_deref().and_then(|s| s.parse().ok()).unwrap_or(0);
            Some(VideoDriveFile { id: f.id, name: f.name, parent_id: parent, mime_type: f.mime_type, kind: "video".into(), size_bytes })
        })
        .collect();

    // 3. Scarica locandine (poster/backdrop/cover) e sottotitoli (.srt/.vtt) del sottoalbero
    let extra_q = "trashed = false and (mimeType contains 'image/' or name contains '.srt' or name contains '.vtt')";
    if let Ok(raw_extra) = list_all_matching(&client, &token, extra_q) {
        for item in raw_extra {
            if let Some(parent) = item.parents.into_iter().find(|p| subtree.contains(p)) {
                let ext = item.name.rsplit('.').next().unwrap_or("");
                let kind = if is_subtitle_ext(ext) { "subtitle" } else if item.mime_type.starts_with("image/") { "image" } else { continue };
                files.push(VideoDriveFile { id: item.id, name: item.name, parent_id: parent, mime_type: item.mime_type, kind: kind.into(), size_bytes: 0 });
            }
        }
    }

    let index = VideoDriveIndex { root_id, root_name, synced_at: now_unix_secs(), folders, files };
    save_video_index(Some(index.clone()))?;

    if !cfg.tmdb_api_key.trim().is_empty() {
        let queries = crate::video_catalog_helpers::collect_tmdb_queries(&index);
        crate::video_tmdb::enrich_missing_titles(&cfg.tmdb_api_key, &queries);
    }
    Ok(index)
}
