// tests/gdrive_tests.rs - Test unitari per parsing link Google Drive, navigazione gdrive:// e validazione
use app_lib::gdrive_models::{GDriveFile, GDriveFolder, GDriveIndex};
use app_lib::gdrive_nav::{
    extract_file_id, file_exists_in_index, get_nav_info, is_gdrive_path,
    scan_gdrive_directory, scan_gdrive_recursive, GDRIVE_ROOT_URI,
};
use app_lib::gdrive_store::save_index;
use app_lib::gdrive_sync::parse_folder_target;

fn build_mock_index() -> GDriveIndex {
    GDriveIndex {
        root_id: "root_music_id".into(),
        root_name: "Music".into(),
        synced_at: 1_700_000_000,
        folders: vec![
            GDriveFolder { id: "f_rock".into(), name: "Pink Floyd".into(), parent_id: Some("root_music_id".into()) },
            GDriveFolder { id: "f_wall".into(), name: "The Wall".into(), parent_id: Some("f_rock".into()) },
        ],
        files: vec![
            GDriveFile { id: "img_1".into(), name: "cover.jpg".into(), parent_id: "f_wall".into(), mime_type: "image/jpeg".into(), is_cover: true, size_bytes: 50_000 },
            GDriveFile { id: "aud_1".into(), name: "01 - Pink Floyd - Comfortably Numb.mp3".into(), parent_id: "f_wall".into(), mime_type: "audio/mpeg".into(), is_cover: false, size_bytes: 8_000_000 },
            GDriveFile { id: "aud_2".into(), name: "Intro.flac".into(), parent_id: "root_music_id".into(), mime_type: "audio/flac".into(), is_cover: false, size_bytes: 85_000_000 },
        ],
    }
}

#[test]
fn test_parse_folder_target_variants() {
    let (id, _) = parse_folder_target("https://drive.google.com/drive/folders/1AbCdEfGhIjKlMnOpQrStUvWx?usp=sharing");
    assert_eq!(id.as_deref(), Some("1AbCdEfGhIjKlMnOpQrStUvWx"));

    let (id_raw, _) = parse_folder_target("1AbCdEfGhIjKlMnOpQrStUvWx");
    assert_eq!(id_raw.as_deref(), Some("1AbCdEfGhIjKlMnOpQrStUvWx"));

    let (id_name, name) = parse_folder_target("Music");
    assert!(id_name.is_none());
    assert_eq!(name, "Music");
}

#[test]
fn test_gdrive_uri_parsing_and_navigation() {
    assert!(is_gdrive_path("gdrive://root"));
    assert!(!is_gdrive_path("/Users/test/Music"));
    assert_eq!(extract_file_id("gdrive://file/aud_1/song.mp3"), Some("aud_1"));
    assert_eq!(extract_file_id("gdrive://cover/img_1/cover.jpg"), Some("img_1"));

    save_index(Some(build_mock_index())).expect("salvataggio indice RAM");

    // Root contiene 1 sottocartella (Pink Floyd) e 1 brano diretto (Intro.flac)
    let root_items = scan_gdrive_directory(GDRIVE_ROOT_URI);
    assert_eq!(root_items.len(), 2);
    assert!(root_items[0].is_dir);
    assert_eq!(root_items[0].name, "Pink Floyd");
    assert!(!root_items[1].is_dir);

    // Scansione ricorsiva dalla root trova tutti e 2 i brani audio con copertina associata
    let all_tracks = scan_gdrive_recursive(GDRIVE_ROOT_URI);
    assert_eq!(all_tracks.len(), 2);
    let numb = all_tracks.iter().find(|t| t.path.contains("aud_1")).expect("brano aud_1");
    assert_eq!(numb.title, "Comfortably Numb");
    assert_eq!(numb.artist.as_deref(), Some("Pink Floyd"));
    assert_eq!(numb.album.as_deref(), Some("The Wall"));
    assert_eq!(numb.cover.as_deref(), Some("gdrive://cover/img_1/cover.jpg"));

    // Breadcrumb e risalita cartella padre
    let (crumb, parent) = get_nav_info("gdrive://folder/f_wall");
    assert_eq!(crumb, "Google Drive / Music / Pink Floyd / The Wall");
    assert_eq!(parent.as_deref(), Some("gdrive://folder/f_rock"));

    let (crumb_rock, parent_rock) = get_nav_info("gdrive://folder/f_rock");
    assert_eq!(crumb_rock, "Google Drive / Music / Pink Floyd");
    assert_eq!(parent_rock.as_deref(), Some(GDRIVE_ROOT_URI));

    // Validazione esistenza brani Drive per playlist persistenti
    assert!(file_exists_in_index("gdrive://file/aud_1/01 - Pink Floyd - Comfortably Numb.mp3"));
    assert!(!file_exists_in_index("gdrive://file/missing_id/ghost.mp3"));

    // Verifica modalità Risparmio Dati: salta FLAC/WAV e file > 20 MB
    let mut cfg = app_lib::gdrive_store::get_config();
    cfg.data_saver = true;
    app_lib::gdrive_store::save_config(cfg).expect("salvataggio data_saver");
    let light_tracks = scan_gdrive_recursive(GDRIVE_ROOT_URI);
    assert_eq!(light_tracks.len(), 1);
    assert!(light_tracks[0].path.contains("aud_1"));
    let mut cfg = app_lib::gdrive_store::get_config();
    cfg.data_saver = false;
    let _ = app_lib::gdrive_store::save_config(cfg);

    save_index(None).expect("pulizia indice");
}
