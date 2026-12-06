// video_parser.rs - Parsing deterministico di titoli, anni, stagioni/episodi e generi da gerarchia cartelle
use std::collections::HashMap;

use crate::gdrive_models::GDriveFolder;

/// Classificazione dedotta dal percorso cartelle su Google Drive
pub struct PathClassification {
    /// Categoria: "movie", "episode" oppure "other"
    pub kind: String,
    /// Eventuale genere estratto dalla sottocartella (es. "Fantascienza", "Azione")
    pub genre: Option<String>,
    /// Nome della serie TV se il video appartiene a "Serie TV/..."
    pub series_name: Option<String>,
    /// Numero stagione dedotto da cartella "Stagione 01" / "Season 1" / "S01"
    pub folder_season: Option<u32>,
    /// Percorso leggibile delle cartelle (es. "Film / Fantascienza")
    pub folder_path: String,
}

/// Ricostruisce la catena di nomi cartella dalla radice fino a `folder_id`
pub fn build_folder_chain(folder_id: &str, root_id: &str, fmap: &HashMap<&str, &GDriveFolder>) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cursor = Some(folder_id);
    let mut depth = 0;
    while let Some(cid) = cursor {
        if cid == root_id || depth > 20 { break; }
        match fmap.get(cid) {
            Some(f) => { parts.push(f.name.clone()); cursor = f.parent_id.as_deref(); }
            None => break,
        }
        depth += 1;
    }
    parts.reverse();
    parts
}

/// Verifica se il nome di una cartella indica una stagione (es. "Stagione 01", "Season 2", "S03")
pub fn parse_season_folder(name: &str) -> Option<u32> {
    let low = name.trim().to_lowercase();
    for prefix in ["stagione", "season", "s"] {
        if let Some(rest) = low.strip_prefix(prefix) {
            let digits: String = rest.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() {
                if let Ok(n) = digits.parse::<u32>() {
                    if n > 0 && n < 100 { return Some(n); }
                }
            }
        }
    }
    None
}

/// Estrae pattern S01E02 o 1x02 dal nome del file video
pub fn parse_season_episode(stem: &str) -> Option<(u32, u32)> {
    let bytes = stem.as_bytes();
    for i in 0..bytes.len() {
        // Pattern S01E02 / s1e2
        if (bytes[i] == b'S' || bytes[i] == b's') && i + 3 < bytes.len() && bytes[i + 1].is_ascii_digit() {
            let s_end = (i + 1..bytes.len()).take_while(|&j| bytes[j].is_ascii_digit()).last().map(|j| j + 1)?;
            if s_end < bytes.len() && (bytes[s_end] == b'E' || bytes[s_end] == b'e') && s_end + 1 < bytes.len() && bytes[s_end + 1].is_ascii_digit() {
                let e_end = (s_end + 1..bytes.len()).take_while(|&j| bytes[j].is_ascii_digit()).last().map(|j| j + 1)?;
                let s = stem[i + 1..s_end].parse().ok()?;
                let e = stem[s_end + 1..e_end].parse().ok()?;
                return Some((s, e));
            }
        }
        // Pattern 1x02 / 01x02
        if (bytes[i] == b'x' || bytes[i] == b'X') && i > 0 && i + 1 < bytes.len() && bytes[i - 1].is_ascii_digit() && bytes[i + 1].is_ascii_digit() {
            let s_start = (0..i).rev().take_while(|&j| bytes[j].is_ascii_digit()).last()?;
            let e_end = (i + 1..bytes.len()).take_while(|&j| bytes[j].is_ascii_digit()).last().map(|j| j + 1)?;
            let s = stem[s_start..i].parse().ok()?;
            let e = stem[i + 1..e_end].parse().ok()?;
            if s < 50 && e < 500 { return Some((s, e)); }
        }
    }
    None
}

/// Estrae un anno (1900-2099) tra parentesi tonde o quadre e restituisce `(titolo_pulito, anno)`
pub fn extract_title_and_year(raw: &str) -> (String, Option<String>) {
    let mut year = None;
    let mut cleaned = raw.replace(['.', '_'], " ");
    let bytes = cleaned.as_bytes();
    for i in 0..bytes.len().saturating_sub(5) {
        if (bytes[i] == b'(' || bytes[i] == b'[') && (bytes[i + 5] == b')' || bytes[i + 5] == b']') {
            if let Ok(y) = cleaned[i + 1..i + 5].parse::<u32>() {
                if (1900..=2099).contains(&y) {
                    year = Some(y.to_string());
                    cleaned = format!("{} {}", &cleaned[..i], &cleaned[i + 6..]);
                    break;
                }
            }
        }
    }
    let normalized = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    (if normalized.is_empty() { raw.to_string() } else { normalized }, year)
}

/// Deduce categoria, genere e serie TV dalla catena di cartelle dentro `blastv/`
pub fn classify_folder_chain(chain: &[String], file_stem: &str) -> PathClassification {
    let folder_path = chain.join(" / ");
    let first = chain.first().map(|s| s.to_lowercase()).unwrap_or_default();
    let has_se = parse_season_episode(file_stem).is_some();

    let is_series_root = first.contains("serie") || first.contains("tv") || first.contains("anime");
    let is_movie_root = first.contains("film") || first.contains("movie") || first.contains("cinema");
    let is_other_root = first.contains("altr") || first.contains("other") || first.contains("clip") || first.contains("extra");

    if is_series_root || (has_se && !is_movie_root) {
        let rest = if is_series_root { &chain[1..] } else { chain };
        let folder_season = rest.last().and_then(|s| parse_season_folder(s));
        let without_season = if folder_season.is_some() { &rest[..rest.len() - 1] } else { rest };
        let (genre, series_name) = match without_season.len() {
            0 => (None, Some(extract_title_and_year(file_stem).0)),
            1 => (None, Some(without_season[0].clone())),
            _ => (Some(without_season[0].clone()), Some(without_season[without_season.len() - 1].clone())),
        };
        return PathClassification { kind: "episode".into(), genre, series_name, folder_season, folder_path };
    }

    if is_other_root {
        let genre = chain.get(1).cloned();
        return PathClassification { kind: "other".into(), genre, series_name: None, folder_season: None, folder_path };
    }

    // Default: Film (sia dentro "Film/..." sia direttamente nella radice di blastv)
    let rest = if is_movie_root { &chain[1..] } else { chain };
    let genre = if rest.len() >= 2 {
        Some(rest[0].clone())
    } else if rest.len() == 1 {
        // Se il nome cartella coincide col titolo del file è la cartella del film, altrimenti è un genere
        let (f_clean, _) = extract_title_and_year(file_stem);
        let (d_clean, _) = extract_title_and_year(&rest[0]);
        if f_clean.to_lowercase().contains(&d_clean.to_lowercase()) { None } else { Some(rest[0].clone()) }
    } else {
        None
    };

    PathClassification { kind: "movie".into(), genre, series_name: None, folder_season: None, folder_path }
}
