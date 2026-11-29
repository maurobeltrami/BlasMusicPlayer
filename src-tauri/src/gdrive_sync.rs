// gdrive_sync.rs - Indicizzazione massiva paginata (3000+ brani in ~5 chiamate API Drive v3)
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

use crate::gdrive_auth::get_valid_access_token;
use crate::gdrive_store::{get_config, now_unix_secs, save_index, GDriveFile, GDriveFolder, GDriveIndex};
use crate::metadata::is_audio;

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

/// Estrae un eventuale Folder ID se l'utente ha incollato un link Google Drive completo
pub fn parse_folder_target(input: &str) -> (Option<String>, String) {
    let trimmed = input.trim();
    if let Some(pos) = trimmed.find("/folders/") {
        let rest = &trimmed[pos + "/folders/".len()..];
        let id = rest.split(['?', '/', '#']).next().unwrap_or("").trim();
        if !id.is_empty() {
            return (Some(id.to_string()), trimmed.to_string());
        }
    }
    let looks_like_id = trimmed.len() >= 20 && trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if looks_like_id {
        return (Some(trimmed.to_string()), trimmed.to_string());
    }
    (None, if trimmed.is_empty() { "Music".to_string() } else { trimmed.to_string() })
}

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

/// Raccoglie tutti gli ID delle sottocartelle discendenti da `root_id` tramite visita BFS in RAM
fn collect_subtree_ids(root_id: &str, all_folders: &[DriveRawItem]) -> HashSet<String> {
    let mut by_parent: HashMap<&str, Vec<&str>> = HashMap::new();
    for f in all_folders {
        for p in &f.parents {
            by_parent.entry(p.as_str()).or_default().push(f.id.as_str());
        }
    }
    let mut visited = HashSet::new();
    let mut queue = vec![root_id];
    visited.insert(root_id.to_string());
    while let Some(curr) = queue.pop() {
        if let Some(children) = by_parent.get(curr) {
            for &child in children {
                if visited.insert(child.to_string()) { queue.push(child); }
            }
        }
    }
    visited
}

/// Sincronizza l'intera cartella musicale su Google Drive e salva l'indice compatto in locale
pub fn sync_drive_library() -> Result<GDriveIndex, String> {
    let token = get_valid_access_token()?;
    let cfg = get_config();
    let (explicit_id, target_name) = parse_folder_target(&cfg.folder_query);
    let client = reqwest::blocking::Client::new();

    // 1. Scarica l'albero delle cartelle (tipicamente 1 sola richiesta HTTP)
    let raw_folders = list_all_matching(&client, &token, "mimeType = 'application/vnd.google-apps.folder' and trashed = false")?;
    let root = if let Some(ref fid) = explicit_id {
        raw_folders.iter().find(|f| f.id == *fid)
    } else {
        raw_folders.iter().find(|f| f.name.eq_ignore_ascii_case(&target_name))
    }
    .ok_or_else(|| format!("Cartella '{}' non trovata su Google Drive. Controlla nome o link.", target_name))?;

    let root_id = root.id.clone();
    let root_name = root.name.clone();
    let subtree = collect_subtree_ids(&root_id, &raw_folders);

    let folders: Vec<GDriveFolder> = raw_folders.iter()
        .filter(|f| f.id != root_id && subtree.contains(&f.id))
        .map(|f| GDriveFolder { id: f.id.clone(), name: f.name.clone(), parent_id: f.parents.first().cloned() })
        .collect();

    // 2. Scarica tutti i file audio (~3-4 richieste paginate per 3000 brani) e filtra per sottoalbero
    let audio_q = "trashed = false and (mimeType contains 'audio/' or name contains '.mp3' or name contains '.flac' or name contains '.m4a' or name contains '.ogg' or name contains '.wav' or name contains '.aac')";
    let raw_audio = list_all_matching(&client, &token, audio_q)?;
    let mut files: Vec<GDriveFile> = raw_audio.into_iter()
        .filter_map(|f| {
            let parent = f.parents.into_iter().find(|p| subtree.contains(p))?;
            let ext = f.name.rsplit('.').next().unwrap_or("");
            if !is_audio(ext) && !f.mime_type.starts_with("audio/") { return None; }
            let size_bytes = f.size.as_deref().and_then(|s| s.parse().ok()).unwrap_or(0);
            Some(GDriveFile { id: f.id, name: f.name, parent_id: parent, mime_type: f.mime_type, is_cover: false, size_bytes })
        })
        .collect();

    // 3. Scarica le sole immagini di copertina (cover/folder/album/front/art) per evitare foto personali
    let cover_q = "trashed = false and mimeType contains 'image/' and (name contains 'cover' or name contains 'folder' or name contains 'album' or name contains 'front' or name contains 'art')";
    if let Ok(raw_covers) = list_all_matching(&client, &token, cover_q) {
        for c in raw_covers {
            if let Some(parent) = c.parents.into_iter().find(|p| subtree.contains(p)) {
                files.push(GDriveFile { id: c.id, name: c.name, parent_id: parent, mime_type: c.mime_type, is_cover: true, size_bytes: 0 });
            }
        }
    }

    let index = GDriveIndex { root_id, root_name, synced_at: now_unix_secs(), folders, files };
    save_index(Some(index.clone()))?;
    Ok(index)
}
