use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::BufReader,
    path::{Path, PathBuf},
};

use chrono::{NaiveDateTime, Utc};
use csv::StringRecord;
use quick_xml::{events::Event, Reader};
use zip::ZipArchive;

use crate::models::{ImportSummary, ImportedActivity, RoutePoint};

#[derive(Debug)]
pub struct ImportResult {
    pub activities: Vec<ImportedActivity>,
    pub summary: ImportSummary,
}

#[derive(Debug)]
struct ActivityRow {
    strava_id: String,
    name: String,
    sport_type: String,
    start_time: Option<String>,
    elapsed_time_s: Option<f64>,
    moving_time_s: Option<f64>,
    distance_m: Option<f64>,
    elevation_gain_m: Option<f64>,
    average_heart_rate: Option<f64>,
    max_heart_rate: Option<f64>,
    filename: String,
}

pub fn import_archive(zip_path: &Path, work_dir: &Path) -> Result<ImportResult, String> {
    if zip_path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| !extension.eq_ignore_ascii_case("zip"))
        .unwrap_or(true)
    {
        return Err("Select a Strava export .zip file.".to_string());
    }

    let started_at = Utc::now().to_rfc3339();
    let source_name = zip_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Strava export")
        .to_string();

    if work_dir.exists() {
        fs::remove_dir_all(work_dir).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(work_dir).map_err(|error| error.to_string())?;
    extract_zip(zip_path, work_dir)?;

    let activities_csv = find_file_named(work_dir, "activities.csv")
        .ok_or_else(|| "Could not find activities.csv in the Strava export.".to_string())?;
    let export_root = activities_csv
        .parent()
        .ok_or_else(|| "Could not resolve the Strava export root.".to_string())?;
    let rows = read_activity_rows(&activities_csv)?;

    let mut seen_ids = HashSet::new();
    let mut activities = Vec::new();
    let mut activities_skipped = 0usize;
    let mut activities_failed = 0usize;
    let mut unsupported_files = 0usize;
    let mut duplicate_activities = 0usize;

    for row in rows {
        if row.filename.trim().is_empty() {
            activities_skipped += 1;
            continue;
        }

        if !seen_ids.insert(row.strava_id.clone()) {
            duplicate_activities += 1;
            activities_skipped += 1;
            continue;
        }

        let lower_filename = row.filename.to_lowercase();
        if !lower_filename.ends_with(".gpx") {
            unsupported_files += 1;
            activities_skipped += 1;
            continue;
        }

        let activity_path = export_root.join(&row.filename);
        if !activity_path.exists() {
            activities_failed += 1;
            continue;
        }

        match parse_gpx(&activity_path) {
            Ok(points) if points.len() > 1 => {
                let bounds = bounds_for_points(&points);
                let coordinates = coordinates_for_points(&points);
                let simplified = simplify_coordinates(&coordinates, 1500);

                activities.push(ImportedActivity {
                    strava_id: row.strava_id,
                    name: row.name,
                    sport_type: row.sport_type,
                    start_time: row.start_time,
                    elapsed_time_s: row.elapsed_time_s,
                    moving_time_s: row.moving_time_s,
                    distance_m: row.distance_m,
                    elevation_gain_m: row.elevation_gain_m,
                    average_heart_rate: row.average_heart_rate,
                    max_heart_rate: row.max_heart_rate,
                    source_filename: row.filename,
                    min_lat: bounds.0,
                    min_lon: bounds.1,
                    max_lat: bounds.2,
                    max_lon: bounds.3,
                    points,
                    route_json: serde_json::to_string(&coordinates)
                        .map_err(|error| error.to_string())?,
                    simplified_route_json: serde_json::to_string(&simplified)
                        .map_err(|error| error.to_string())?,
                });
            }
            Ok(_) => {
                activities_skipped += 1;
            }
            Err(_) => {
                activities_failed += 1;
            }
        }
    }

    let points_imported = activities
        .iter()
        .map(|activity| activity.points.len())
        .sum();
    let finished_at = Utc::now().to_rfc3339();
    let summary = ImportSummary {
        source_name,
        activities_imported: activities.len(),
        activities_skipped,
        activities_failed,
        unsupported_files,
        duplicate_activities,
        points_imported,
        started_at,
        finished_at,
    };

    Ok(ImportResult {
        activities,
        summary,
    })
}

fn extract_zip(zip_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|error| error.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|error| error.to_string())?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let Some(enclosed_name) = entry.enclosed_name() else {
            continue;
        };
        let out_path = destination.join(enclosed_name);

        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|error| error.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let mut outfile = File::create(&out_path).map_err(|error| error.to_string())?;
            std::io::copy(&mut entry, &mut outfile).map_err(|error| error.to_string())?;
        }
    }

    Ok(())
}

fn find_file_named(root: &Path, file_name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.eq_ignore_ascii_case(file_name))
                .unwrap_or(false)
        {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_file_named(&path, file_name) {
                return Some(found);
            }
        }
    }
    None
}

fn read_activity_rows(csv_path: &Path) -> Result<Vec<ActivityRow>, String> {
    let mut reader = csv::Reader::from_path(csv_path).map_err(|error| error.to_string())?;
    let headers = reader.headers().map_err(|error| error.to_string())?.clone();
    let header_index = header_index(&headers);
    let mut rows = Vec::new();

    for record in reader.records() {
        let record = record.map_err(|error| error.to_string())?;
        let strava_id = get_field(&record, &header_index, "Activity ID").unwrap_or_default();
        let filename = get_field(&record, &header_index, "Filename").unwrap_or_default();

        if strava_id.is_empty() {
            continue;
        }

        rows.push(ActivityRow {
            strava_id,
            name: get_field(&record, &header_index, "Activity Name")
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "Untitled activity".to_string()),
            sport_type: get_field(&record, &header_index, "Activity Type")
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "Activity".to_string()),
            start_time: get_field(&record, &header_index, "Activity Date")
                .and_then(|value| normalize_activity_date(&value)),
            elapsed_time_s: get_field(&record, &header_index, "Elapsed Time")
                .and_then(|value| parse_f64(&value)),
            moving_time_s: get_field(&record, &header_index, "Moving Time")
                .and_then(|value| parse_f64(&value)),
            distance_m: parse_distance_m(&record, &header_index),
            elevation_gain_m: get_field(&record, &header_index, "Elevation Gain")
                .and_then(|value| parse_f64(&value)),
            average_heart_rate: get_last_field(&record, &header_index, "Average Heart Rate")
                .and_then(|value| parse_f64(&value)),
            max_heart_rate: get_last_field(&record, &header_index, "Max Heart Rate")
                .and_then(|value| parse_f64(&value)),
            filename,
        });
    }

    Ok(rows)
}

fn header_index(headers: &StringRecord) -> HashMap<String, Vec<usize>> {
    let mut index = HashMap::new();
    for (position, header) in headers.iter().enumerate() {
        index
            .entry(header.to_string())
            .or_insert_with(Vec::new)
            .push(position);
    }
    index
}

fn get_field(
    record: &StringRecord,
    header_index: &HashMap<String, Vec<usize>>,
    header: &str,
) -> Option<String> {
    header_index
        .get(header)
        .and_then(|indices| indices.first())
        .and_then(|index| record.get(*index))
        .map(|value| value.trim().to_string())
}

fn get_last_field(
    record: &StringRecord,
    header_index: &HashMap<String, Vec<usize>>,
    header: &str,
) -> Option<String> {
    header_index
        .get(header)
        .and_then(|indices| indices.last())
        .and_then(|index| record.get(*index))
        .map(|value| value.trim().to_string())
}

fn parse_f64(value: &str) -> Option<f64> {
    if value.trim().is_empty() {
        None
    } else {
        value.parse::<f64>().ok()
    }
}

fn parse_distance_m(
    record: &StringRecord,
    header_index: &HashMap<String, Vec<usize>>,
) -> Option<f64> {
    let distance_indices = header_index.get("Distance")?;
    if distance_indices.len() > 1 {
        return distance_indices
            .last()
            .and_then(|index| record.get(*index))
            .and_then(parse_f64);
    }

    get_field(record, header_index, "Distance")
        .and_then(|value| parse_f64(&value))
        .map(|distance| {
            if distance > 0.0 && distance < 1000.0 {
                distance * 1000.0
            } else {
                distance
            }
        })
}

fn normalize_activity_date(value: &str) -> Option<String> {
    let formats = [
        "%b %d, %Y, %I:%M:%S %p",
        "%b %e, %Y, %I:%M:%S %p",
        "%b %d, %Y, %H:%M:%S",
        "%b %e, %Y, %H:%M:%S",
    ];

    for format in formats {
        if let Ok(date) = NaiveDateTime::parse_from_str(value, format) {
            return Some(date.format("%Y-%m-%dT%H:%M:%S").to_string());
        }
    }

    Some(value.to_string())
}

fn parse_gpx(path: &Path) -> Result<Vec<RoutePoint>, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut reader = Reader::from_reader(BufReader::new(file));
    reader.config_mut().trim_text(true);

    let mut buffer = Vec::new();
    let mut points = Vec::new();
    let mut current_point: Option<RoutePoint> = None;
    let mut active_tag: Option<Vec<u8>> = None;

    loop {
        match reader
            .read_event_into(&mut buffer)
            .map_err(|error| error.to_string())?
        {
            Event::Start(event) => {
                let name = event.name().as_ref().to_vec();
                if name.as_slice() == b"trkpt" {
                    let mut lat = None;
                    let mut lon = None;
                    for attribute in event.attributes().flatten() {
                        if attribute.key.as_ref() == b"lat" {
                            lat = std::str::from_utf8(attribute.value.as_ref())
                                .ok()
                                .and_then(|value| value.parse::<f64>().ok());
                        }
                        if attribute.key.as_ref() == b"lon" {
                            lon = std::str::from_utf8(attribute.value.as_ref())
                                .ok()
                                .and_then(|value| value.parse::<f64>().ok());
                        }
                    }
                    if let (Some(lat), Some(lon)) = (lat, lon) {
                        current_point = Some(RoutePoint {
                            lat,
                            lon,
                            elevation_m: None,
                            recorded_at: None,
                        });
                    }
                } else if current_point.is_some()
                    && (name.as_slice() == b"ele" || name.as_slice() == b"time")
                {
                    active_tag = Some(name);
                }
            }
            Event::Text(text) => {
                if let (Some(point), Some(tag)) = (current_point.as_mut(), active_tag.as_ref()) {
                    let value = text
                        .decode()
                        .map_err(|error| error.to_string())?
                        .to_string();
                    if tag.as_slice() == b"ele" {
                        point.elevation_m = value.parse::<f64>().ok();
                    } else if tag.as_slice() == b"time" {
                        point.recorded_at = Some(value);
                    }
                }
            }
            Event::End(event) => {
                let name = event.name().as_ref().to_vec();
                if name.as_slice() == b"trkpt" {
                    if let Some(point) = current_point.take() {
                        points.push(point);
                    }
                }
                active_tag = None;
            }
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }

    Ok(points)
}

fn bounds_for_points(points: &[RoutePoint]) -> (f64, f64, f64, f64) {
    points.iter().fold(
        (90.0, 180.0, -90.0, -180.0),
        |(min_lat, min_lon, max_lat, max_lon), point| {
            (
                min_lat.min(point.lat),
                min_lon.min(point.lon),
                max_lat.max(point.lat),
                max_lon.max(point.lon),
            )
        },
    )
}

fn coordinates_for_points(points: &[RoutePoint]) -> Vec<[f64; 2]> {
    points.iter().map(|point| [point.lon, point.lat]).collect()
}

fn simplify_coordinates(coordinates: &[[f64; 2]], max_points: usize) -> Vec<[f64; 2]> {
    if coordinates.len() <= max_points {
        return coordinates.to_vec();
    }

    let stride = (coordinates.len() as f64 / max_points as f64).ceil() as usize;
    let mut simplified: Vec<[f64; 2]> = coordinates.iter().step_by(stride).copied().collect();
    if let Some(last) = coordinates.last() {
        if simplified.last() != Some(last) {
            simplified.push(*last);
        }
    }
    simplified
}
