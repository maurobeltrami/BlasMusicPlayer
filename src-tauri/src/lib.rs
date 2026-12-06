mod commands;
mod dto;
mod gdrive_auth;
mod gdrive_commands;
pub mod gdrive_models;
pub mod gdrive_nav;
pub mod gdrive_playlists;
mod gdrive_proxy;
pub mod gdrive_store;
pub mod gdrive_sync;
mod metadata;
mod server;
mod state;
mod tv_commands;
mod tv_lan_html;
pub mod tv_lan_setup;
pub mod tv_profile_io;
pub mod validator;
pub mod validator_index;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    server::start_audio_server();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_music_dir,
            commands::get_common_dirs,
            commands::get_stream_url,
            commands::get_cover_url,
            commands::scan_directory,
            commands::scan_folder_recursive,
            commands::pick_audio_folder,
            state::load_app_state,
            state::save_app_state,
            validator::resolve_tracks_batch,
            gdrive_commands::gdrive_get_status,
            gdrive_commands::gdrive_save_config,
            gdrive_commands::gdrive_start_login,
            gdrive_commands::gdrive_sync_library,
            gdrive_commands::gdrive_disconnect,
            gdrive_commands::gdrive_get_nav_info,
            gdrive_commands::gdrive_set_data_saver,
            gdrive_commands::gdrive_get_cloud_playlists,
            tv_commands::tv_start_lan_setup,
            tv_commands::tv_stop_lan_setup,
            tv_commands::tv_get_lan_setup_status,
            tv_commands::tv_export_drive_profile,
            tv_commands::tv_import_drive_json,
        ])
        .setup(|app| {
            gdrive_store::init_store(app.handle());
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
