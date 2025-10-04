use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use rusqlite::{Connection, Result as SqlResult, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

// Data Models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reading {
    pub id: String,
    pub systolic: u32,
    pub diastolic: u32,
    pub pulse: u32,
    pub timestamp: DateTime<Utc>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub height: f32,
    pub height_unit: String,
    pub weight: f32,
    pub weight_unit: String,
    pub age: u32,
    pub gender: String,
}

// Database Management
pub struct AppState {
    pub db: Mutex<Connection>,
}

fn get_db_path() -> PathBuf {
    if let Some(proj_dirs) = ProjectDirs::from("com", "erikhorton", "blood_pressure_tracker") {
        let data_dir = proj_dirs.data_dir();
        std::fs::create_dir_all(data_dir).unwrap();
        data_dir.join("bp_tracker.db")
    } else {
        PathBuf::from("bp_tracker.db")
    }
}

fn init_database() -> SqlResult<Connection> {
    let db_path = get_db_path();
    let conn = Connection::open(db_path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS readings (
            id TEXT PRIMARY KEY,
            systolic INTEGER NOT NULL,
            diastolic INTEGER NOT NULL,
            pulse INTEGER NOT NULL,
            timestamp TEXT NOT NULL,
            note TEXT
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS user_config (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            height REAL NOT NULL,
            height_unit TEXT NOT NULL,
            weight REAL NOT NULL,
            weight_unit TEXT NOT NULL,
            age INTEGER NOT NULL,
            gender TEXT NOT NULL
        )",
        [],
    )?;

    Ok(conn)
}

// Tauri Commands
#[tauri::command]
fn add_reading(
    state: tauri::State<AppState>,
    systolic: u32,
    diastolic: u32,
    pulse: u32,
    timestamp: String,
    note: Option<String>,
) -> Result<Reading, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let timestamp_dt: DateTime<Utc> = timestamp
        .parse()
        .map_err(|e| format!("Invalid timestamp: {}", e))?;

    let db = state.db.lock().unwrap();
    db.execute(
        "INSERT INTO readings (id, systolic, diastolic, pulse, timestamp, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![&id, systolic, diastolic, pulse, timestamp_dt.to_rfc3339(), note],
    ).map_err(|e| e.to_string())?;

    Ok(Reading {
        id,
        systolic,
        diastolic,
        pulse,
        timestamp: timestamp_dt,
        note,
    })
}

#[tauri::command]
fn get_all_readings(state: tauri::State<AppState>) -> Result<Vec<Reading>, String> {
    let db = state.db.lock().unwrap();
    let mut stmt = db
        .prepare("SELECT id, systolic, diastolic, pulse, timestamp, note FROM readings ORDER BY timestamp DESC")
        .map_err(|e| e.to_string())?;

    let readings = stmt
        .query_map([], |row| {
            let timestamp_str: String = row.get(4)?;
            let timestamp: DateTime<Utc> = timestamp_str.parse().unwrap();

            Ok(Reading {
                id: row.get(0)?,
                systolic: row.get(1)?,
                diastolic: row.get(2)?,
                pulse: row.get(3)?,
                timestamp,
                note: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(readings)
}

#[tauri::command]
fn get_reading(state: tauri::State<AppState>, id: String) -> Result<Reading, String> {
    let db = state.db.lock().unwrap();
    let mut stmt = db
        .prepare(
            "SELECT id, systolic, diastolic, pulse, timestamp, note FROM readings WHERE id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let reading = stmt
        .query_row([&id], |row| {
            let timestamp_str: String = row.get(4)?;
            let timestamp: DateTime<Utc> = timestamp_str.parse().unwrap();

            Ok(Reading {
                id: row.get(0)?,
                systolic: row.get(1)?,
                diastolic: row.get(2)?,
                pulse: row.get(3)?,
                timestamp,
                note: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(reading)
}

#[tauri::command]
fn update_reading(
    state: tauri::State<AppState>,
    id: String,
    systolic: u32,
    diastolic: u32,
    pulse: u32,
    timestamp: String,
    note: Option<String>,
) -> Result<(), String> {
    let timestamp_dt: DateTime<Utc> = timestamp
        .parse()
        .map_err(|e| format!("Invalid timestamp: {}", e))?;

    let db = state.db.lock().unwrap();
    db.execute(
        "UPDATE readings SET systolic = ?1, diastolic = ?2, pulse = ?3, timestamp = ?4, note = ?5 WHERE id = ?6",
        params![systolic, diastolic, pulse, timestamp_dt.to_rfc3339(), note, &id],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn delete_reading(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.execute("DELETE FROM readings WHERE id = ?1", params![&id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let conn = init_database().expect("Failed to initialize database");

    tauri::Builder::default()
        .manage(AppState {
            db: Mutex::new(conn),
        })
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            add_reading,
            get_all_readings,
            get_reading,
            update_reading,
            delete_reading,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
