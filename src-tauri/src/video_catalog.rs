// video_catalog.rs - Costruzione del catalogo stile Netflix/Prime Video da indice Drive, TMDB e progresso locale
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::gdrive_models::GDriveFolder;
use crate::gdrive_store::get_config as get_gdrive_config;
use crate::video_catalog_helpers::{find_drive_image, find_subtitles};
use crate::video_models::{SeriesGroupDto, VideoCatalogDto, VideoDriveFile, VideoItemDto};
use crate::video_parser::{build_folder_chain, classify_folder_chain, extract_title_and_year, parse_season_episode};
use crate::video_store::{get_all_progress, get_tmdb_cache, get_video_config, get_video_index};
use crate::video_tmdb::cache_key;

/// Costruisce l'intero catalogo Video pronto per il frontend (Film, Serie TV, Altri, Continua a guardare, Generi)
pub fn build_video_catalog() -> VideoCatalogDto {
    let gcfg = get_gdrive_config();
    let vcfg = get_video_config();
    let connected = gcfg.refresh_token.is_some() || gcfg.access_token.is_some();
    let Some(idx) = get_video_index() else {
        return VideoCatalogDto {
            connected, root_name: None, video_folder_query: vcfg.video_folder_query,
            has_tmdb_key: !vcfg.tmdb_api_key.trim().is_empty(), synced_at: 0,
            movies: vec![], series: vec![], others: vec![], continue_watching: vec![], genres: vec![],
        };
    };

    let fmap: HashMap<&str, &GDriveFolder> = idx.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut images: HashMap<&str, Vec<&VideoDriveFile>> = HashMap::new();
    let mut subs: HashMap<&str, Vec<&VideoDriveFile>> = HashMap::new();
    for f in &idx.files {
        if f.kind == "image" { images.entry(f.parent_id.as_str()).or_default().push(f); }
        else if f.kind == "subtitle" { subs.entry(f.parent_id.as_str()).or_default().push(f); }
    }

    let tmdb = get_tmdb_cache();
    let progress_map = get_all_progress();
    let (mut movies, mut others, mut continue_watching) = (Vec::new(), Vec::new(), Vec::new());
    let mut series_map: BTreeMap<String, Vec<VideoItemDto>> = BTreeMap::new();
    let mut genres_set: BTreeSet<String> = BTreeSet::new();

    for f in idx.files.iter().filter(|f| f.kind == "video") {
        let stem = f.name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&f.name);
        let chain = build_folder_chain(&f.parent_id, &idx.root_id, &fmap);
        let cls = classify_folder_chain(&chain, stem);
        let (clean_title, year_opt) = extract_title_and_year(stem);
        let (se_s, se_e) = parse_season_episode(stem).map(|(s, e)| (Some(s), Some(e))).unwrap_or((cls.folder_season, None));
        let series_clean = cls.series_name.as_deref().map(|s| extract_title_and_year(s).0);
        let tmdb_hit = if cls.kind == "movie" { tmdb.get(&cache_key("movie", &clean_title)) }
            else if cls.kind == "episode" { series_clean.as_deref().and_then(|s| tmdb.get(&cache_key("tv", s))) }
            else { None };

        let mut item_genres = tmdb_hit.map(|m| m.genres.clone()).unwrap_or_default();
        if item_genres.is_empty() { item_genres.push(cls.genre.clone().unwrap_or_else(|| "Generale".into())); }
        for g in &item_genres { genres_set.insert(g.clone()); }

        let uri = format!("gdrive://file/{}/{}", f.id, f.name);
        let prog = progress_map.get(&uri).cloned();
        let item = VideoItemDto {
            id: f.id.clone(), uri: uri.clone(),
            title: if cls.kind == "movie" { tmdb_hit.map(|m| m.title.clone()).unwrap_or(clean_title) } else { clean_title },
            year: tmdb_hit.and_then(|m| m.year.clone()).or(year_opt),
            kind: cls.kind.clone(), genres: item_genres,
            overview: tmdb_hit.map(|m| m.overview.clone()).unwrap_or_default(),
            poster_url: find_drive_image(&f.parent_id, &fmap, &images, false).or_else(|| tmdb_hit.and_then(|m| m.poster_url.clone())),
            backdrop_url: find_drive_image(&f.parent_id, &fmap, &images, true).or_else(|| tmdb_hit.and_then(|m| m.backdrop_url.clone())),
            rating: tmdb_hit.and_then(|m| m.rating),
            series_name: series_clean.clone(), season: se_s, episode: se_e,
            subtitles: find_subtitles(f, &subs), folder_path: cls.folder_path, size_bytes: f.size_bytes,
            progress: prog.clone(),
        };

        if let Some(ref p) = prog {
            if !p.completed && p.position_secs > 15.0 { continue_watching.push(item.clone()); }
        }
        match cls.kind.as_str() {
            "movie" => movies.push(item),
            "episode" => { series_map.entry(series_clean.unwrap_or_else(|| "Serie TV".into())).or_default().push(item); }
            _ => others.push(item),
        }
    }

    movies.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    others.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    continue_watching.sort_by(|a, b| b.progress.as_ref().map(|p| p.updated_at).cmp(&a.progress.as_ref().map(|p| p.updated_at)));

    let series: Vec<SeriesGroupDto> = series_map.into_iter().map(|(name, mut eps)| {
        eps.sort_by_key(|e| (e.season.unwrap_or(1), e.episode.unwrap_or(9999), e.title.to_lowercase()));
        let seasons: Vec<u32> = eps.iter().map(|e| e.season.unwrap_or(1)).collect::<BTreeSet<_>>().into_iter().collect();
        let first = &eps[0];
        SeriesGroupDto {
            id: format!("series-{}", name.to_lowercase().replace(' ', "-")), title: name,
            year: first.year.clone(), genres: first.genres.clone(), overview: first.overview.clone(),
            poster_url: first.poster_url.clone(), backdrop_url: first.backdrop_url.clone(),
            rating: first.rating, seasons, episodes: eps,
        }
    }).collect();

    VideoCatalogDto {
        connected, root_name: Some(idx.root_name), video_folder_query: vcfg.video_folder_query,
        has_tmdb_key: !vcfg.tmdb_api_key.trim().is_empty(), synced_at: idx.synced_at,
        movies, series, others, continue_watching, genres: genres_set.into_iter().collect(),
    }
}
