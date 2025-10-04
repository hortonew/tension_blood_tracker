use chrono::{DateTime, Utc};
use rusqlite::params;
use tauri::State;

use crate::db::AppState;
use crate::models::Reading;

#[tauri::command]
pub fn add_reading(
    state: State<AppState>,
    systolic: u32,
    diastolic: u32,
    pulse: u32,
    timestamp: String,
    note: Option<String>,
) -> Result<Reading, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let timestamp_dt: DateTime<Utc> = timestamp.parse().map_err(|e| format!("Invalid timestamp: {}", e))?;
    let db = state.db.lock().unwrap();
    db.execute(
        "INSERT INTO readings (id, systolic, diastolic, pulse, timestamp, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![&id, systolic, diastolic, pulse, timestamp_dt.to_rfc3339(), note],
    )
    .map_err(|e| e.to_string())?;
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
pub fn get_all_readings(state: State<AppState>) -> Result<Vec<Reading>, String> {
    let db = state.db.lock().unwrap();
    let mut stmt = db
        .prepare("SELECT id, systolic, diastolic, pulse, timestamp, note FROM readings ORDER BY timestamp DESC")
        .map_err(|e| e.to_string())?;
    let readings = stmt
        .query_map([], |row| {
            let ts: String = row.get(4)?;
            let timestamp: DateTime<Utc> = ts.parse().unwrap();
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
pub fn get_reading(state: State<AppState>, id: String) -> Result<Reading, String> {
    let db = state.db.lock().unwrap();
    let mut stmt = db
        .prepare("SELECT id, systolic, diastolic, pulse, timestamp, note FROM readings WHERE id = ?1")
        .map_err(|e| e.to_string())?;
    let reading = stmt
        .query_row([&id], |row| {
            let ts: String = row.get(4)?;
            let timestamp: DateTime<Utc> = ts.parse().unwrap();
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
pub fn update_reading(
    state: State<AppState>,
    id: String,
    systolic: u32,
    diastolic: u32,
    pulse: u32,
    timestamp: String,
    note: Option<String>,
) -> Result<(), String> {
    let timestamp_dt: DateTime<Utc> = timestamp.parse().map_err(|e| format!("Invalid timestamp: {}", e))?;
    let db = state.db.lock().unwrap();
    db.execute(
        "UPDATE readings SET systolic = ?1, diastolic = ?2, pulse = ?3, timestamp = ?4, note = ?5 WHERE id = ?6",
        params![systolic, diastolic, pulse, timestamp_dt.to_rfc3339(), note, &id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_reading(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.execute("DELETE FROM readings WHERE id = ?1", params![&id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
