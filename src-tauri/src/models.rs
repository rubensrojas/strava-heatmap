use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ImportedActivity {
    pub strava_id: String,
    pub name: String,
    pub sport_type: String,
    pub start_time: Option<String>,
    pub elapsed_time_s: Option<f64>,
    pub moving_time_s: Option<f64>,
    pub distance_m: Option<f64>,
    pub elevation_gain_m: Option<f64>,
    pub average_heart_rate: Option<f64>,
    pub max_heart_rate: Option<f64>,
    pub source_filename: String,
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
    pub points: Vec<RoutePoint>,
    pub route_json: String,
    pub simplified_route_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutePoint {
    pub lat: f64,
    pub lon: f64,
    pub elevation_m: Option<f64>,
    pub recorded_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub source_name: String,
    pub activities_imported: usize,
    pub activities_skipped: usize,
    pub activities_failed: usize,
    pub unsupported_files: usize,
    pub duplicate_activities: usize,
    pub points_imported: usize,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub has_data: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryStats {
    pub has_data: bool,
    pub total_activities: i64,
    pub total_distance_m: f64,
    pub total_moving_time_s: f64,
    pub total_elevation_gain_m: f64,
    pub total_points: i64,
    pub earliest_activity: Option<String>,
    pub latest_activity: Option<String>,
    pub last_import: Option<ImportSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityListItem {
    pub id: i64,
    pub strava_id: String,
    pub name: String,
    pub sport_type: String,
    pub start_time: Option<String>,
    pub distance_m: Option<f64>,
    pub moving_time_s: Option<f64>,
    pub elapsed_time_s: Option<f64>,
    pub elevation_gain_m: Option<f64>,
    pub average_heart_rate: Option<f64>,
    pub max_heart_rate: Option<f64>,
    pub source_filename: String,
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
    pub point_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutePayload {
    pub id: i64,
    pub strava_id: String,
    pub name: String,
    pub sport_type: String,
    pub start_time: Option<String>,
    pub distance_m: Option<f64>,
    pub moving_time_s: Option<f64>,
    pub elapsed_time_s: Option<f64>,
    pub elevation_gain_m: Option<f64>,
    pub average_heart_rate: Option<f64>,
    pub max_heart_rate: Option<f64>,
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
    pub coordinates: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatPoint {
    pub lat: f64,
    pub lon: f64,
    pub weight: f64,
}
