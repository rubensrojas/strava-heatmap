use std::path::PathBuf;

use tauri::{Manager, State};

use crate::{
    importer,
    models::{ActivityListItem, AppStatus, HeatPoint, ImportSummary, RoutePayload, SummaryStats},
    storage, AppState,
};

#[tauri::command]
pub fn get_app_status(state: State<'_, AppState>) -> Result<AppStatus, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    Ok(AppStatus {
        has_data: storage::has_data(&conn).map_err(|error| error.to_string())?,
    })
}

#[tauri::command]
pub fn reset_data(state: State<'_, AppState>) -> Result<(), String> {
    let mut conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::reset_data(&mut conn).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn import_strava_archive(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<ImportSummary, String> {
    let archive_path = PathBuf::from(path);
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let work_dir = app_data_dir.join("import-work");
    let result = match importer::import_archive(&archive_path, &work_dir) {
        Ok(result) => result,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&work_dir);
            return Err(error);
        }
    };

    if result.activities.is_empty() {
        let _ = std::fs::remove_dir_all(&work_dir);
        return Err("No supported GPS activities were found in this export.".to_string());
    }

    let mut conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::replace_all_data(&mut conn, &result.activities, &result.summary)
        .map_err(|error| error.to_string())?;

    let _ = std::fs::remove_dir_all(&work_dir);

    Ok(result.summary)
}

#[tauri::command]
pub fn get_summary(state: State<'_, AppState>) -> Result<SummaryStats, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::get_summary(&conn).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_latest_activities(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<ActivityListItem>, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::get_latest_activities(&conn, limit.unwrap_or(80).clamp(1, 10_000))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_routes(state: State<'_, AppState>) -> Result<Vec<RoutePayload>, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::get_routes(&conn).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_activity_detail(
    state: State<'_, AppState>,
    activity_id: i64,
) -> Result<Option<ActivityListItem>, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::get_activity_detail(&conn, activity_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_heat_points(
    state: State<'_, AppState>,
    max_points: Option<i64>,
) -> Result<Vec<HeatPoint>, String> {
    let conn = storage::open_connection(&state.db_path).map_err(|error| error.to_string())?;
    storage::get_heat_points(&conn, max_points.unwrap_or(18000).clamp(1000, 50000))
        .map_err(|error| error.to_string())
}
