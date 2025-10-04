use chrono::Utc;
use log::info;
use rusqlite::params;
use tauri::{Manager, State};

use crate::config::get_config;
use crate::db::AppState;
use crate::models::{DataBackup, to_backup_config};
use crate::readings::get_all_readings;

#[tauri::command]
pub async fn export_data(state: State<'_, AppState>, file_path: String) -> Result<String, String> {
    let readings = get_all_readings(state.clone())?;
    let config = to_backup_config(get_config(state)?);
    let backup = DataBackup {
        readings,
        config,
        exported_at: Utc::now(),
    };
    let json = serde_json::to_string_pretty(&backup).map_err(|e| format!("Failed to serialize data: {}", e))?;
    std::fs::write(&file_path, json).map_err(|e| format!("Failed to write file: {}", e))?;
    Ok(format!(
        "Successfully exported {} readings and configuration",
        backup.readings.len()
    ))
}

#[tauri::command]
pub async fn export_data_android(app: tauri::AppHandle, state: State<'_, AppState>, file_name: String) -> Result<String, String> {
    use std::fs;
    use std::fs::File;
    use std::io::Write;
    use std::path::PathBuf;
    let readings = get_all_readings(state.clone())?;
    let config = to_backup_config(get_config(state)?);
    let backup = DataBackup {
        readings,
        config,
        exported_at: Utc::now(),
    };
    let download_dir = {
        let candidates: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("/storage/emulated/0/Download")),
            Some(PathBuf::from("/storage/emulated/0/Downloads")),
            app.path().download_dir().ok(),
        ];
        let mut selected = None;
        for path in candidates.into_iter().flatten() {
            if fs::create_dir_all(&path).is_ok() {
                let test = path.join(".test_write");
                if fs::write(&test, b"test").is_ok() {
                    let _ = fs::remove_file(&test);
                    info!("Data Export: Using writable directory: {:?}", path);
                    selected = Some(path);
                    break;
                }
            }
        }
        selected.unwrap_or_else(|| {
            let app_dir = app.path().app_data_dir().expect("Failed to get app data directory");
            info!("Data Export: No public Download accessible, using app data dir: {:?}", app_dir);
            app_dir
        })
    };
    std::fs::create_dir_all(&download_dir).map_err(|e| format!("Failed to create directory {:?}: {}", download_dir, e))?;
    let file_path = download_dir.join(&file_name);
    let json = serde_json::to_string_pretty(&backup).map_err(|e| format!("Failed to serialize data: {}", e))?;
    let mut f = File::create(&file_path).map_err(|e| format!("Failed to write file: {}", e))?;
    f.write_all(json.as_bytes()).map_err(|e| format!("Failed to write file: {}", e))?;
    Ok(format!(
        "✓ Exported {} readings and configuration\n\nFile saved: {}\n\nFull path:\n{}",
        backup.readings.len(),
        file_name,
        file_path.display()
    ))
}

#[tauri::command]
pub async fn import_data(state: State<'_, AppState>, file_path: String) -> Result<String, String> {
    info!("Starting data import from: {}", file_path);
    let json = std::fs::read_to_string(&file_path).map_err(|e| format!("Failed to read file: {}", e))?;
    let backup: DataBackup = serde_json::from_str(&json).map_err(|e| format!("Failed to parse backup file: {}", e))?;
    info!("Parsed backup with {} readings", backup.readings.len());
    {
        let db = state.db.lock().unwrap();
        db.execute("DELETE FROM readings", [])
            .map_err(|e| format!("Failed to clear readings: {}", e))?;
        db.execute("DELETE FROM user_config", [])
            .map_err(|e| format!("Failed to clear config: {}", e))?;
        for r in &backup.readings {
            db.execute(
                "INSERT INTO readings (id, systolic, diastolic, pulse, timestamp, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![&r.id, r.systolic, r.diastolic, r.pulse, r.timestamp.to_rfc3339(), r.note],
            )
            .map_err(|e| format!("Failed to import reading: {}", e))?;
        }
        if let Some(cfg) = &backup.config {
            db.execute("INSERT INTO user_config (id, height, height_unit, weight, weight_unit, age, gender, show_ideal_ranges)  VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, 0)", params![cfg.height, &cfg.height_unit, cfg.weight, &cfg.weight_unit, cfg.age, &cfg.gender]) .map_err(|e| format!("Failed to import config: {}", e))?;
        }
    }
    info!("Import completed successfully");
    Ok(format!(
        "Successfully imported {} readings and configuration from backup created on {}",
        backup.readings.len(),
        backup.exported_at.format("%Y-%m-%d %H:%M:%S")
    ))
}

#[tauri::command]
pub async fn import_data_android(state: State<'_, AppState>, json_content: String) -> Result<String, String> {
    info!("Starting Android data import");
    let backup: DataBackup = serde_json::from_str(&json_content).map_err(|e| format!("Failed to parse backup file: {}", e))?;
    info!("Parsed backup with {} readings", backup.readings.len());
    {
        let db = state.db.lock().unwrap();
        db.execute("DELETE FROM readings", [])
            .map_err(|e| format!("Failed to clear readings: {}", e))?;
        db.execute("DELETE FROM user_config", [])
            .map_err(|e| format!("Failed to clear config: {}", e))?;
        for r in &backup.readings {
            db.execute(
                "INSERT INTO readings (id, systolic, diastolic, pulse, timestamp, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![&r.id, r.systolic, r.diastolic, r.pulse, r.timestamp.to_rfc3339(), r.note],
            )
            .map_err(|e| format!("Failed to import reading: {}", e))?;
        }
        if let Some(cfg) = &backup.config {
            db.execute("INSERT INTO user_config (id, height, height_unit, weight, weight_unit, age, gender, show_ideal_ranges)  VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, 0)", params![cfg.height, &cfg.height_unit, cfg.weight, &cfg.weight_unit, cfg.age, &cfg.gender]) .map_err(|e| format!("Failed to import config: {}", e))?;
        }
    }
    info!("Android import completed successfully");
    Ok(format!(
        "✓ Successfully imported {} readings and configuration\n\nBackup created: {}",
        backup.readings.len(),
        backup.exported_at.format("%Y-%m-%d %H:%M:%S")
    ))
}
