// video_catalog_helpers.rs - Helper per risoluzione immagini Drive, sottotitoli e query TMDB
use std::collections::{BTreeSet, HashMap};

use crate::gdrive_models::GDriveFolder;
use crate::server::get_server_port;
use crate::video_models::{SubtitleDto, VideoDriveFile, VideoDriveIndex};
use crate::video_parser::{build_folder_chain, classify_folder_chain, extract_title_and_year};
use crate::video_tmdb::cache_key;

/// Raccoglie le query `(media_type, titolo, anno)` da arricchire su TMDB durante la sincronizzazione
pub fn collect_tmdb_queries(idx: &VideoDriveIndex) -> Vec<(String, String, Option<String>)> {
    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for f in idx.files.iter().filter(|f| f.kind == "video") {
        let stem = f.name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&f.name);
        let chain = build_folder_chain(&f.parent_id, &idx.root_id, &fmap);
        let cls = classify_folder_chain(&chain, stem);
        if cls.kind == "other" { continue; }
        let (mtype, raw_title) = if cls.kind == "episode" {
            ("tv", cls.series_name.unwrap_or_else(|| stem.to_string()))
        } else {
            ("movie", stem.to_string())
        };
        let (title, year) = extract_title_and_year(&raw_title);
        if seen.insert(cache_key(mtype, &title)) {
            out.push((mtype.to_string(), title, year));
        }
    }
    out
}

/// Restituisce l'URL HTTP locale del proxy per una copertina/poster su Drive
fn drive_cover_url(file: &VideoDriveFile) -> String {
    let port = get_server_port();
    let uri = format!("gdrive://cover/{}/{}", file.id, file.name);
    let encoded: String = url::form_urlencoded::byte_serialize(uri.as_bytes()).collect();
    format!("http://127.0.0.1:{port}/cover?path={encoded}")
}

/// Cerca un'immagine (poster o backdrop) nella cartella corrente o nella cartella padre
pub fn find_drive_image(
    folder_id: &str,
    fmap: &HashMap<&str, &GDriveFolder>,
    images: &HashMap<&str, Vec<&VideoDriveFile>>,
    want_backdrop: bool,
) -> Option<String> {
    let candidates = [Some(folder_id), fmap.get(folder_id).and_then(|f| f.parent_id.as_deref())];
    for cid in candidates.into_iter().flatten() {
        if let Some(list) = images.get(cid) {
            let preferred = list.iter().find(|img| {
                let low = img.name.to_lowercase();
                if want_backdrop { low.contains("backdrop") || low.contains("fanart") || low.contains("banner") }
                else { low.contains("poster") || low.contains("cover") || low.contains("folder") }
            });
            if let Some(img) = preferred.or_else(|| if want_backdrop { None } else { list.first() }) {
                return Some(drive_cover_url(img));
            }
        }
    }
    None
}

/// Associa i sottotitoli (.srt/.vtt) nella stessa cartella a un file video
pub fn find_subtitles(
    video: &VideoDriveFile,
    subs_by_folder: &HashMap<&str, Vec<&VideoDriveFile>>,
) -> Vec<SubtitleDto> {
    let Some(list) = subs_by_folder.get(video.parent_id.as_str()) else { return Vec::new(); };
    let v_stem = video.name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&video.name).to_lowercase();
    list.iter()
        .filter(|s| s.name.to_lowercase().starts_with(&v_stem) || list.len() == 1)
        .map(|s| {
            let low = s.name.to_lowercase();
            let lang = if low.contains(".en.") || low.contains("_en") { "en" } else { "it" };
            let label = if lang == "en" { "English" } else { "Italiano" };
            SubtitleDto { label: format!("{} ({})", label, s.name), lang: lang.into(), uri: format!("gdrive://file/{}/{}", s.id, s.name) }
        })
        .collect()
}
