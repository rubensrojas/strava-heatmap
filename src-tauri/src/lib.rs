mod commands;
mod importer;
mod models;
mod storage;

use std::path::PathBuf;

use tauri::Manager;

#[derive(Clone)]
pub struct AppState {
    pub db_path: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("strava-heatmap.sqlite3");
            storage::initialize_database(&db_path)
                .map_err(|error| Box::<dyn std::error::Error>::from(error.to_string()))?;
            app.manage(AppState { db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_status,
            commands::reset_data,
            commands::import_strava_archive,
            commands::get_summary,
            commands::get_latest_activities,
            commands::get_routes,
            commands::get_activity_detail,
            commands::get_heat_points,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
