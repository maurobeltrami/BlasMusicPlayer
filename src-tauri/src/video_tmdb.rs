// video_tmdb.rs - Arricchimento metadati opzionale BYOK tramite TMDB API v3 con cache locale
use serde::Deserialize;
use std::time::Duration;

use crate::video_models::TmdbMeta;
use crate::video_store::{get_tmdb_cache, save_tmdb_cache};

const TMDB_BASE: &str = "https://api.themoviedb.org/3";
const IMG_POSTER: &str = "https://image.tmdb.org/t/p/w500";
const IMG_BACKDROP: &str = "https://image.tmdb.org/t/p/w1280";

#[derive(Deserialize)]
struct TmdbSearchResp {
    #[serde(default)]
    results: Vec<TmdbResult>,
}

#[derive(Deserialize)]
struct TmdbResult {
    title: Option<String>,
    name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    #[serde(default)]
    overview: String,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    #[serde(default)]
    genre_ids: Vec<u32>,
    vote_average: Option<f32>,
}

/// Traduce gli ID numerici dei generi TMDB in etichette italiane pulite
fn tmdb_genre_it(id: u32) -> Option<&'static str> {
    match id {
        28 => Some("Azione"),
        12 => Some("Avventura"),
        16 => Some("Animazione"),
        35 => Some("Commedia"),
        80 => Some("Crime"),
        99 => Some("Documentario"),
        18 => Some("Drammatico"),
        10751 => Some("Famiglia"),
        14 => Some("Fantasy"),
        36 => Some("Storico"),
        27 => Some("Horror"),
        10402 => Some("Musica"),
        9648 => Some("Mistero"),
        10749 => Some("Romantico"),
        878 => Some("Fantascienza"),
        53 => Some("Thriller"),
        10752 => Some("Guerra"),
        37 => Some("Western"),
        10759 => Some("Azione & Avventura"),
        10762 => Some("Bambini"),
        10765 => Some("Sci-Fi & Fantasy"),
        10768 => Some("Guerra & Politica"),
        _ => None,
    }
}

/// Costruisce la chiave canonica di cache TMDB (es. "movie:matrix" o "tv:breaking bad")
pub fn cache_key(media_type: &str, title: &str) -> String {
    format!("{}:{}", media_type, title.trim().to_lowercase())
}

/// Interroga TMDB API v3 per un singolo film o serie TV (supporta sia API Key v3 sia Bearer Read Token v4)
fn query_tmdb(
    client: &reqwest::blocking::Client,
    api_key: &str,
    media_type: &str,
    title: &str,
    year: Option<&str>,
) -> Option<TmdbMeta> {
    let endpoint = if media_type == "tv" { "search/tv" } else { "search/movie" };
    let url = format!("{TMDB_BASE}/{endpoint}");
    let mut req = client.get(&url).query(&[("query", title), ("language", "it-IT")]);

    // Supporta automaticamente sia chiave corta v3 (?api_key=...) sia JWT Bearer Token v4
    if api_key.len() > 60 {
        req = req.bearer_auth(api_key);
    } else {
        req = req.query(&[("api_key", api_key)]);
    }
    if let Some(y) = year {
        let param = if media_type == "tv" { "first_air_date_year" } else { "year" };
        req = req.query(&[(param, y)]);
    }

    let resp = req.send().ok()?;
    if !resp.status().is_success() { return None; }
    let parsed: TmdbSearchResp = resp.json().ok()?;
    let first = parsed.results.into_iter().next()?;

    let final_title = first.title.or(first.name).unwrap_or_else(|| title.to_string());
    let final_year = first.release_date.or(first.first_air_date).and_then(|d| d.get(0..4).map(|s| s.to_string()));
    let genres: Vec<String> = first.genre_ids.iter().filter_map(|id| tmdb_genre_it(*id).map(|s| s.to_string())).collect();

    Some(TmdbMeta {
        title: final_title,
        year: final_year,
        genres,
        overview: first.overview,
        poster_url: first.poster_path.map(|p| format!("{IMG_POSTER}{p}")),
        backdrop_url: first.backdrop_path.map(|p| format!("{IMG_BACKDROP}{p}")),
        rating: first.vote_average.filter(|&v| v > 0.0),
    })
}

/// Arricchisce una lista di `(media_type, titolo, anno_opzionale)` salvando i risultati in cache locale
pub fn enrich_missing_titles(api_key: &str, queries: &[(String, String, Option<String>)]) {
    let key = api_key.trim();
    if key.is_empty() || queries.is_empty() { return; }

    let mut cache = get_tmdb_cache();
    let Ok(client) = reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() else { return; };
    let mut changed = false;

    for (mtype, title, year) in queries {
        let ck = cache_key(mtype, title);
        if cache.contains_key(&ck) { continue; }
        if let Some(meta) = query_tmdb(&client, key, mtype, title, year.as_deref()) {
            cache.insert(ck, meta);
            changed = true;
        }
    }
    if changed {
        let _ = save_tmdb_cache(cache);
    }
}
