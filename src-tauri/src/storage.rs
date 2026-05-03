use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::models::{
    ActivityListItem, HeatPoint, ImportSummary, ImportedActivity, RoutePayload, SummaryStats,
};

pub fn initialize_database(db_path: &Path) -> rusqlite::Result<()> {
    let conn = Connection::open(db_path)?;
    run_migrations(&conn)
}

pub fn open_connection(db_path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    run_migrations(&conn)?;
    Ok(conn)
}

fn run_migrations(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS imports (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            imported_at TEXT NOT NULL,
            source_name TEXT NOT NULL,
            activities_imported INTEGER NOT NULL,
            activities_skipped INTEGER NOT NULL,
            activities_failed INTEGER NOT NULL,
            unsupported_files INTEGER NOT NULL,
            duplicate_activities INTEGER NOT NULL,
            points_imported INTEGER NOT NULL,
            started_at TEXT NOT NULL,
            finished_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS activities (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            strava_id TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            sport_type TEXT NOT NULL,
            start_time TEXT,
            elapsed_time_s REAL,
            moving_time_s REAL,
            distance_m REAL,
            elevation_gain_m REAL,
            source_filename TEXT NOT NULL,
            min_lat REAL NOT NULL,
            min_lon REAL NOT NULL,
            max_lat REAL NOT NULL,
            max_lon REAL NOT NULL,
            point_count INTEGER NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS activity_points (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            activity_id INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
            sequence INTEGER NOT NULL,
            lat REAL NOT NULL,
            lon REAL NOT NULL,
            elevation_m REAL,
            recorded_at TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_activity_points_activity_id
            ON activity_points(activity_id);

        CREATE INDEX IF NOT EXISTS idx_activity_points_lat_lon
            ON activity_points(lat, lon);

        CREATE TABLE IF NOT EXISTS activity_routes (
            activity_id INTEGER PRIMARY KEY REFERENCES activities(id) ON DELETE CASCADE,
            simplified_route_json TEXT NOT NULL,
            raw_route_json TEXT NOT NULL
        );

        INSERT OR IGNORE INTO schema_migrations (version, applied_at)
            VALUES (1, datetime('now'));
        ",
    )?;

    ensure_column(conn, "activities", "average_heart_rate", "REAL")?;
    ensure_column(conn, "activities", "max_heart_rate", "REAL")?;
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (2, datetime('now'))",
        [],
    )?;

    repair_inflated_distances(conn)?;
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (3, datetime('now'))",
        [],
    )?;

    Ok(())
}

fn ensure_column(
    conn: &Connection,
    table_name: &str,
    column_name: &str,
    column_type: &str,
) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table_name})"))?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let existing_column: String = row.get(1)?;
        if existing_column == column_name {
            return Ok(());
        }
    }

    conn.execute(
        &format!("ALTER TABLE {table_name} ADD COLUMN {column_name} {column_type}"),
        [],
    )?;
    Ok(())
}

fn repair_inflated_distances(conn: &Connection) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare(
        "
        SELECT a.id, a.distance_m, r.raw_route_json
        FROM activities a
        JOIN activity_routes r ON r.activity_id = a.id
        WHERE a.distance_m IS NOT NULL
        ",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, f64>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;

    let mut repairs = Vec::new();
    for row in rows {
        let (activity_id, stored_distance_m, raw_route_json) = row?;
        let Ok(coordinates) = serde_json::from_str::<Vec<[f64; 2]>>(&raw_route_json) else {
            continue;
        };
        let computed_distance_m = route_distance_m(&coordinates);
        if computed_distance_m > 0.0 && stored_distance_m / computed_distance_m > 100.0 {
            repairs.push((activity_id, stored_distance_m / 1000.0));
        }
    }

    for (activity_id, repaired_distance_m) in repairs {
        conn.execute(
            "UPDATE activities SET distance_m = ?1 WHERE id = ?2",
            params![repaired_distance_m, activity_id],
        )?;
    }

    Ok(())
}

fn route_distance_m(coordinates: &[[f64; 2]]) -> f64 {
    coordinates
        .windows(2)
        .map(|pair| haversine_m(pair[0][1], pair[0][0], pair[1][1], pair[1][0]))
        .sum()
}

fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let earth_radius_m = 6_371_000.0;
    let lat1 = lat1.to_radians();
    let lat2 = lat2.to_radians();
    let delta_lat = (lat2 - lat1).abs();
    let delta_lon = (lon2 - lon1).abs().to_radians();
    let a =
        (delta_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
    2.0 * earth_radius_m * a.sqrt().asin()
}

pub fn has_data(conn: &Connection) -> rusqlite::Result<bool> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM activities", [], |row| row.get(0))?;
    Ok(count > 0)
}

pub fn reset_data(conn: &mut Connection) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM activity_points", [])?;
    tx.execute("DELETE FROM activity_routes", [])?;
    tx.execute("DELETE FROM activities", [])?;
    tx.execute("DELETE FROM imports", [])?;
    tx.commit()
}

pub fn replace_all_data(
    conn: &mut Connection,
    activities: &[ImportedActivity],
    summary: &ImportSummary,
) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM activity_points", [])?;
    tx.execute("DELETE FROM activity_routes", [])?;
    tx.execute("DELETE FROM activities", [])?;
    tx.execute("DELETE FROM imports", [])?;

    let now = Utc::now().to_rfc3339();

    for activity in activities {
        tx.execute(
            "
            INSERT INTO activities (
                strava_id, name, sport_type, start_time, elapsed_time_s, moving_time_s,
                distance_m, elevation_gain_m, average_heart_rate, max_heart_rate,
                source_filename, min_lat, min_lon, max_lat, max_lon, point_count, created_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
            ",
            params![
                activity.strava_id,
                activity.name,
                activity.sport_type,
                activity.start_time,
                activity.elapsed_time_s,
                activity.moving_time_s,
                activity.distance_m,
                activity.elevation_gain_m,
                activity.average_heart_rate,
                activity.max_heart_rate,
                activity.source_filename,
                activity.min_lat,
                activity.min_lon,
                activity.max_lat,
                activity.max_lon,
                activity.points.len() as i64,
                now,
            ],
        )?;
        let activity_id = tx.last_insert_rowid();

        {
            let mut stmt = tx.prepare(
                "
                INSERT INTO activity_points (
                    activity_id, sequence, lat, lon, elevation_m, recorded_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
            )?;
            for (index, point) in activity.points.iter().enumerate() {
                stmt.execute(params![
                    activity_id,
                    index as i64,
                    point.lat,
                    point.lon,
                    point.elevation_m,
                    point.recorded_at,
                ])?;
            }
        }

        tx.execute(
            "
            INSERT INTO activity_routes (activity_id, simplified_route_json, raw_route_json)
            VALUES (?1, ?2, ?3)
            ",
            params![
                activity_id,
                activity.simplified_route_json,
                activity.route_json
            ],
        )?;
    }

    tx.execute(
        "
        INSERT INTO imports (
            imported_at, source_name, activities_imported, activities_skipped,
            activities_failed, unsupported_files, duplicate_activities, points_imported,
            started_at, finished_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ",
        params![
            Utc::now().to_rfc3339(),
            summary.source_name,
            summary.activities_imported as i64,
            summary.activities_skipped as i64,
            summary.activities_failed as i64,
            summary.unsupported_files as i64,
            summary.duplicate_activities as i64,
            summary.points_imported as i64,
            summary.started_at,
            summary.finished_at,
        ],
    )?;

    tx.commit()
}

pub fn get_summary(conn: &Connection) -> rusqlite::Result<SummaryStats> {
    let has_data = has_data(conn)?;
    let (
        total_activities,
        total_distance_m,
        total_moving_time_s,
        total_elevation_gain_m,
        total_points,
        earliest_activity,
        latest_activity,
    ): (i64, f64, f64, f64, i64, Option<String>, Option<String>) = conn.query_row(
        "
        SELECT
            COUNT(*),
            COALESCE(SUM(distance_m), 0),
            COALESCE(SUM(moving_time_s), 0),
            COALESCE(SUM(elevation_gain_m), 0),
            COALESCE(SUM(point_count), 0),
            MIN(start_time),
            MAX(start_time)
        FROM activities
        ",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        },
    )?;

    let last_import = conn
        .query_row(
            "
            SELECT source_name, activities_imported, activities_skipped, activities_failed,
                unsupported_files, duplicate_activities, points_imported, started_at, finished_at
            FROM imports
            ORDER BY id DESC
            LIMIT 1
            ",
            [],
            |row| {
                Ok(ImportSummary {
                    source_name: row.get(0)?,
                    activities_imported: row.get::<_, i64>(1)? as usize,
                    activities_skipped: row.get::<_, i64>(2)? as usize,
                    activities_failed: row.get::<_, i64>(3)? as usize,
                    unsupported_files: row.get::<_, i64>(4)? as usize,
                    duplicate_activities: row.get::<_, i64>(5)? as usize,
                    points_imported: row.get::<_, i64>(6)? as usize,
                    started_at: row.get(7)?,
                    finished_at: row.get(8)?,
                })
            },
        )
        .optional()?;

    Ok(SummaryStats {
        has_data,
        total_activities,
        total_distance_m,
        total_moving_time_s,
        total_elevation_gain_m,
        total_points,
        earliest_activity,
        latest_activity,
        last_import,
    })
}

pub fn get_latest_activities(
    conn: &Connection,
    limit: i64,
) -> rusqlite::Result<Vec<ActivityListItem>> {
    let mut stmt = conn.prepare(
        "
        SELECT id, strava_id, name, sport_type, start_time, distance_m, moving_time_s,
            elapsed_time_s, elevation_gain_m, average_heart_rate, max_heart_rate,
            source_filename, min_lat, min_lon, max_lat, max_lon, point_count
        FROM activities
        ORDER BY start_time DESC, id DESC
        LIMIT ?1
        ",
    )?;
    let rows = stmt.query_map([limit], activity_from_row)?;
    rows.collect()
}

pub fn get_activity_detail(
    conn: &Connection,
    activity_id: i64,
) -> rusqlite::Result<Option<ActivityListItem>> {
    conn.query_row(
        "
        SELECT id, strava_id, name, sport_type, start_time, distance_m, moving_time_s,
            elapsed_time_s, elevation_gain_m, average_heart_rate, max_heart_rate,
            source_filename, min_lat, min_lon, max_lat, max_lon, point_count
        FROM activities
        WHERE id = ?1
        ",
        [activity_id],
        activity_from_row,
    )
    .optional()
}

pub fn get_routes(conn: &Connection) -> rusqlite::Result<Vec<RoutePayload>> {
    let mut stmt = conn.prepare(
        "
        SELECT a.id, a.strava_id, a.name, a.sport_type, a.start_time, a.distance_m,
            a.moving_time_s, a.elapsed_time_s, a.elevation_gain_m, a.average_heart_rate,
            a.max_heart_rate, a.min_lat, a.min_lon, a.max_lat, a.max_lon,
            r.simplified_route_json
        FROM activities a
        JOIN activity_routes r ON r.activity_id = a.id
        ORDER BY a.start_time DESC, a.id DESC
        ",
    )?;
    let rows = stmt.query_map([], |row| {
        let json: String = row.get(15)?;
        let coordinates = serde_json::from_str::<Vec<[f64; 2]>>(&json).unwrap_or_default();
        Ok(RoutePayload {
            id: row.get(0)?,
            strava_id: row.get(1)?,
            name: row.get(2)?,
            sport_type: row.get(3)?,
            start_time: row.get(4)?,
            distance_m: row.get(5)?,
            moving_time_s: row.get(6)?,
            elapsed_time_s: row.get(7)?,
            elevation_gain_m: row.get(8)?,
            average_heart_rate: row.get(9)?,
            max_heart_rate: row.get(10)?,
            min_lat: row.get(11)?,
            min_lon: row.get(12)?,
            max_lat: row.get(13)?,
            max_lon: row.get(14)?,
            coordinates,
        })
    })?;
    rows.collect()
}

pub fn get_heat_points(conn: &Connection, max_points: i64) -> rusqlite::Result<Vec<HeatPoint>> {
    let total: i64 =
        conn.query_row("SELECT COUNT(*) FROM activity_points", [], |row| row.get(0))?;
    let stride = (total / max_points.max(1)).max(1);
    let mut stmt = conn.prepare(
        "
        SELECT lat, lon
        FROM activity_points
        WHERE sequence % ?1 = 0
        LIMIT ?2
        ",
    )?;
    let rows = stmt.query_map(params![stride, max_points], |row| {
        Ok(HeatPoint {
            lat: row.get(0)?,
            lon: row.get(1)?,
            weight: 1.0,
        })
    })?;
    rows.collect()
}

fn activity_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ActivityListItem> {
    Ok(ActivityListItem {
        id: row.get(0)?,
        strava_id: row.get(1)?,
        name: row.get(2)?,
        sport_type: row.get(3)?,
        start_time: row.get(4)?,
        distance_m: row.get(5)?,
        moving_time_s: row.get(6)?,
        elapsed_time_s: row.get(7)?,
        elevation_gain_m: row.get(8)?,
        average_heart_rate: row.get(9)?,
        max_heart_rate: row.get(10)?,
        source_filename: row.get(11)?,
        min_lat: row.get(12)?,
        min_lon: row.get(13)?,
        max_lat: row.get(14)?,
        max_lon: row.get(15)?,
        point_count: row.get(16)?,
    })
}
