use chrono::{DateTime, Utc};
use log::info;
use rusqlite::{Connection, Result as SqlResult, params};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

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
    #[serde(default)]
    pub show_ideal_ranges: bool,
}

// Database Management
pub struct AppState {
    pub db: Mutex<Connection>,
}

fn get_db_path(app: &tauri::AppHandle) -> PathBuf {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data directory");

    std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");
    app_data_dir.join("bp_tracker.db")
}

fn init_database(app: &tauri::AppHandle) -> SqlResult<Connection> {
    let db_path = get_db_path(app);
    eprintln!("Database path: {:?}", db_path);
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
            gender TEXT NOT NULL,
            show_ideal_ranges INTEGER NOT NULL DEFAULT 0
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

#[tauri::command]
fn save_config(
    state: tauri::State<AppState>,
    height: f32,
    height_unit: String,
    weight: f32,
    weight_unit: String,
    age: u32,
    gender: String,
    show_ideal_ranges: bool,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();

    // Use INSERT OR REPLACE to handle both insert and update
    db.execute(
        "INSERT OR REPLACE INTO user_config (id, height, height_unit, weight, weight_unit, age, gender, show_ideal_ranges) 
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![height, &height_unit, weight, &weight_unit, age, &gender, show_ideal_ranges as i32],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn get_config(state: tauri::State<AppState>) -> Result<Option<UserConfig>, String> {
    let db = state.db.lock().unwrap();

    let result = db.query_row(
        "SELECT height, height_unit, weight, weight_unit, age, gender, show_ideal_ranges FROM user_config WHERE id = 1",
        [],
        |row| {
            Ok(UserConfig {
                height: row.get(0)?,
                height_unit: row.get(1)?,
                weight: row.get(2)?,
                weight_unit: row.get(3)?,
                age: row.get(4)?,
                gender: row.get(5)?,
                show_ideal_ranges: row.get::<_, i32>(6)? != 0,
            })
        },
    );

    match result {
        Ok(config) => Ok(Some(config)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
async fn export_to_csv(
    state: tauri::State<'_, AppState>,
    file_path: String,
) -> Result<String, String> {
    let readings = get_all_readings(state)?;

    let file = File::create(&file_path).map_err(|e| {
        format!(
            "Failed to create file at '{}': {}. Path may not be writable.",
            file_path, e
        )
    })?;
    let mut wtr = csv::Writer::from_writer(file);

    // Write header
    wtr.write_record(&[
        "Date & Time",
        "Systolic (mmHg)",
        "Diastolic (mmHg)",
        "Heart Rate (bpm)",
        "Note",
    ])
    .map_err(|e| format!("Failed to write CSV header: {}", e))?;

    // Write data
    for reading in &readings {
        let formatted_time = reading.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();
        wtr.write_record(&[
            formatted_time,
            reading.systolic.to_string(),
            reading.diastolic.to_string(),
            reading.pulse.to_string(),
            reading.note.as_ref().unwrap_or(&String::new()).clone(),
        ])
        .map_err(|e| format!("Failed to write CSV record: {}", e))?;
    }

    wtr.flush()
        .map_err(|e| format!("Failed to flush CSV: {}", e))?;

    Ok(format!(
        "Successfully exported {} readings to CSV at: {}",
        readings.len(),
        file_path
    ))
}

// Android-friendly export that saves to Downloads directory
#[tauri::command]
async fn export_to_csv_android(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    file_name: String,
) -> Result<String, String> {
    let readings = get_all_readings(state)?;

    // Try multiple Android Download directory paths with write test
    let download_dir = {
        let mut candidates: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("/storage/emulated/0/Download")),
            Some(PathBuf::from("/storage/emulated/0/Downloads")),
            app.path().download_dir().ok(),
        ];

        let mut selected = None;
        for candidate in candidates {
            if let Some(path) = candidate {
                if std::fs::create_dir_all(&path).is_ok() {
                    let test_file = path.join(".test_write");
                    if std::fs::write(&test_file, b"test").is_ok() {
                        let _ = std::fs::remove_file(&test_file);
                        info!("CSV: Using writable directory: {:?}", path);
                        selected = Some(path);
                        break;
                    }
                }
            }
        }

        selected.unwrap_or_else(|| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");
            info!(
                "CSV: No public Download accessible, using app data dir: {:?}",
                app_dir
            );
            app_dir
        })
    };

    info!("CSV: Final directory: {:?}", download_dir);

    std::fs::create_dir_all(&download_dir)
        .map_err(|e| format!("Failed to create directory {:?}: {}", download_dir, e))?;

    let file_path = download_dir.join(&file_name);
    info!("CSV: Full file path: {:?}", file_path);

    let file = File::create(&file_path).map_err(|e| {
        format!(
            "Failed to create file at '{}': {}. Directory: {}",
            file_path.display(),
            e,
            download_dir.display()
        )
    })?;
    let mut wtr = csv::Writer::from_writer(file);

    // Write header
    wtr.write_record(&[
        "Date & Time",
        "Systolic (mmHg)",
        "Diastolic (mmHg)",
        "Heart Rate (bpm)",
        "Note",
    ])
    .map_err(|e| format!("Failed to write CSV header: {}", e))?;

    // Write data
    for reading in &readings {
        let formatted_time = reading.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();
        wtr.write_record(&[
            formatted_time,
            reading.systolic.to_string(),
            reading.diastolic.to_string(),
            reading.pulse.to_string(),
            reading.note.as_ref().unwrap_or(&String::new()).clone(),
        ])
        .map_err(|e| format!("Failed to write CSV record: {}", e))?;
    }

    wtr.flush()
        .map_err(|e| format!("Failed to flush CSV: {}", e))?;

    info!("CSV: Successfully wrote file to: {:?}", file_path);

    Ok(format!(
        "✓ Exported {} readings\n\nFile saved: {}\n\nFull path:\n{}",
        readings.len(),
        file_name,
        file_path.display()
    ))
}

// Android-friendly PDF export
#[tauri::command]
async fn export_to_pdf_android(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    file_name: String,
) -> Result<String, String> {
    use printpdf::*;

    let readings = get_all_readings(state)?;

    // Try multiple Android Download directory paths with write test
    let download_dir = {
        let candidates: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("/storage/emulated/0/Download")),
            Some(PathBuf::from("/storage/emulated/0/Downloads")),
            app.path().download_dir().ok(),
        ];

        let mut selected = None;
        for candidate in candidates {
            if let Some(path) = candidate {
                if std::fs::create_dir_all(&path).is_ok() {
                    let test_file = path.join(".test_write");
                    if std::fs::write(&test_file, b"test").is_ok() {
                        let _ = std::fs::remove_file(&test_file);
                        info!("PDF: Using writable directory: {:?}", path);
                        selected = Some(path);
                        break;
                    }
                }
            }
        }

        selected.unwrap_or_else(|| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");
            info!(
                "PDF: No public Download accessible, using app data dir: {:?}",
                app_dir
            );
            app_dir
        })
    };

    info!("PDF: Final directory: {:?}", download_dir);

    std::fs::create_dir_all(&download_dir)
        .map_err(|e| format!("Failed to create directory {:?}: {}", download_dir, e))?;

    let file_path = download_dir.join(&file_name);
    info!("PDF: Full file path: {:?}", file_path);

    // Create PDF document (A4 size)
    let (doc, page1, layer1) =
        PdfDocument::new("Blood Pressure Readings", Mm(210.0), Mm(297.0), "Layer 1");
    let current_layer = doc.get_page(page1).get_layer(layer1);

    // Use built-in font
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Font error: {}", e))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Font error: {}", e))?;

    // Title
    current_layer.use_text(
        "Blood Pressure Export Report",
        24.0,
        Mm(20.0),
        Mm(270.0),
        &font_bold,
    );
    current_layer.use_text(
        &format!("Generated: {}", Utc::now().format("%Y-%m-%d %H:%M:%S")),
        12.0,
        Mm(20.0),
        Mm(260.0),
        &font,
    );

    // Summary statistics
    let mut y_pos = 240.0;
    current_layer.use_text("Summary Statistics", 16.0, Mm(20.0), Mm(y_pos), &font_bold);
    y_pos -= 10.0;

    if !readings.is_empty() {
        let avg_sys: f32 =
            readings.iter().map(|r| r.systolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_dia: f32 =
            readings.iter().map(|r| r.diastolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_pulse: f32 =
            readings.iter().map(|r| r.pulse as f32).sum::<f32>() / readings.len() as f32;

        current_layer.use_text(
            &format!("Total Readings: {}", readings.len()),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 6.0;
        current_layer.use_text(
            &format!("Average Blood Pressure: {:.0}/{:.0} mmHg", avg_sys, avg_dia),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 6.0;
        current_layer.use_text(
            &format!("Average Heart Rate: {:.0} bpm", avg_pulse),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 15.0;
    }

    // Recent readings table
    current_layer.use_text(
        "Recent Readings (Last 25)",
        16.0,
        Mm(20.0),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    // Table header
    current_layer.use_text("Date & Time", 10.0, Mm(20.0), Mm(y_pos), &font_bold);
    current_layer.use_text("BP (Sys/Dia)", 10.0, Mm(70.0), Mm(y_pos), &font_bold);
    current_layer.use_text("Heart Rate", 10.0, Mm(120.0), Mm(y_pos), &font_bold);
    current_layer.use_text("Note", 10.0, Mm(160.0), Mm(y_pos), &font_bold);
    y_pos -= 6.0;

    // Table rows
    for reading in readings.iter().take(25) {
        if y_pos < 30.0 {
            break; // Prevent overflow on first page
        }

        let formatted_time = reading.timestamp.format("%Y-%m-%d %H:%M").to_string();
        current_layer.use_text(&formatted_time, 9.0, Mm(20.0), Mm(y_pos), &font);
        current_layer.use_text(
            &format!("{}/{}", reading.systolic, reading.diastolic),
            9.0,
            Mm(70.0),
            Mm(y_pos),
            &font,
        );
        current_layer.use_text(
            &format!("{} bpm", reading.pulse),
            9.0,
            Mm(120.0),
            Mm(y_pos),
            &font,
        );

        if let Some(note) = &reading.note {
            let truncated = if note.len() > 20 {
                format!("{}...", &note[..17])
            } else {
                note.clone()
            };
            current_layer.use_text(&truncated, 8.0, Mm(160.0), Mm(y_pos), &font);
        }

        y_pos -= 5.0;
    }

    // Save PDF
    doc.save(&mut std::io::BufWriter::new(
        File::create(&file_path).map_err(|e| {
            format!(
                "Failed to create PDF at '{}': {}. Directory: {}",
                file_path.display(),
                e,
                download_dir.display()
            )
        })?,
    ))
    .map_err(|e| format!("Failed to save PDF: {}", e))?;

    info!("PDF: Successfully wrote PDF to: {:?}", file_path);

    Ok(format!(
        "✓ Exported PDF with {} readings\n\nFile saved: {}\n\nFull path:\n{}",
        readings.len(),
        file_name,
        file_path.display()
    ))
}

#[tauri::command]
async fn export_to_pdf(
    state: tauri::State<'_, AppState>,
    file_path: String,
) -> Result<String, String> {
    use printpdf::*;

    let readings = get_all_readings(state)?;

    // Create PDF document (A4 size)
    let (doc, page1, layer1) =
        PdfDocument::new("Blood Pressure Readings", Mm(210.0), Mm(297.0), "Layer 1");
    let current_layer = doc.get_page(page1).get_layer(layer1);

    // Use built-in font
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Font error: {}", e))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Font error: {}", e))?;

    // Title
    current_layer.use_text(
        "Blood Pressure Export Report",
        24.0,
        Mm(20.0),
        Mm(270.0),
        &font_bold,
    );
    current_layer.use_text(
        &format!("Generated: {}", Utc::now().format("%Y-%m-%d %H:%M:%S")),
        12.0,
        Mm(20.0),
        Mm(260.0),
        &font,
    );

    // Summary statistics
    let mut y_pos = 240.0;
    current_layer.use_text("Summary Statistics", 16.0, Mm(20.0), Mm(y_pos), &font_bold);
    y_pos -= 10.0;

    if !readings.is_empty() {
        let avg_sys: f32 =
            readings.iter().map(|r| r.systolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_dia: f32 =
            readings.iter().map(|r| r.diastolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_pulse: f32 =
            readings.iter().map(|r| r.pulse as f32).sum::<f32>() / readings.len() as f32;

        current_layer.use_text(
            &format!("Total Readings: {}", readings.len()),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 6.0;
        current_layer.use_text(
            &format!("Average Blood Pressure: {:.0}/{:.0} mmHg", avg_sys, avg_dia),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 6.0;
        current_layer.use_text(
            &format!("Average Heart Rate: {:.0} bpm", avg_pulse),
            12.0,
            Mm(20.0),
            Mm(y_pos),
            &font,
        );
        y_pos -= 15.0;
    }

    // Recent readings table
    current_layer.use_text(
        "Recent Readings (Last 25)",
        16.0,
        Mm(20.0),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    // Table header
    current_layer.use_text("Date & Time", 10.0, Mm(20.0), Mm(y_pos), &font_bold);
    current_layer.use_text("BP (Sys/Dia)", 10.0, Mm(70.0), Mm(y_pos), &font_bold);
    current_layer.use_text("Heart Rate", 10.0, Mm(120.0), Mm(y_pos), &font_bold);
    current_layer.use_text("Note", 10.0, Mm(160.0), Mm(y_pos), &font_bold);
    y_pos -= 6.0;

    // Table rows
    for reading in readings.iter().take(25) {
        if y_pos < 30.0 {
            break; // Prevent overflow on first page
        }

        let formatted_time = reading.timestamp.format("%Y-%m-%d %H:%M").to_string();
        current_layer.use_text(&formatted_time, 9.0, Mm(20.0), Mm(y_pos), &font);
        current_layer.use_text(
            &format!("{}/{}", reading.systolic, reading.diastolic),
            9.0,
            Mm(70.0),
            Mm(y_pos),
            &font,
        );
        current_layer.use_text(
            &format!("{} bpm", reading.pulse),
            9.0,
            Mm(120.0),
            Mm(y_pos),
            &font,
        );

        if let Some(note) = &reading.note {
            let truncated = if note.len() > 20 {
                format!("{}...", &note[..17])
            } else {
                note.clone()
            };
            current_layer.use_text(&truncated, 8.0, Mm(160.0), Mm(y_pos), &font);
        }

        y_pos -= 5.0;
    }

    // Save PDF
    doc.save(&mut std::io::BufWriter::new(
        File::create(&file_path).map_err(|e| format!("Failed to create PDF file: {}", e))?,
    ))
    .map_err(|e| format!("Failed to save PDF: {}", e))?;

    Ok(format!("Successfully exported {} readings", readings.len()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            add_reading,
            get_all_readings,
            get_reading,
            update_reading,
            delete_reading,
            save_config,
            get_config,
            export_to_csv,
            export_to_pdf,
            export_to_csv_android,
            export_to_pdf_android,
        ])
        .setup(|app| {
            let conn = init_database(&app.handle()).expect("Failed to initialize database");
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
