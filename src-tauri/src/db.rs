use rusqlite::{Connection, Result as SqlResult};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager; // bring extension trait for app.path()

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn get_db_path(app: &tauri::AppHandle) -> PathBuf {
    let app_data_dir = app.path().app_data_dir().expect("Failed to get app data directory");
    std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");
    app_data_dir.join("bp_tracker.db")
}

pub fn init_database(app: &tauri::AppHandle) -> SqlResult<Connection> {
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

    let column_exists = conn.prepare("SELECT show_ideal_ranges FROM user_config LIMIT 1").is_ok();
    if !column_exists {
        eprintln!("Adding show_ideal_ranges column to existing database");
        conn.execute(
            "ALTER TABLE user_config ADD COLUMN show_ideal_ranges INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    Ok(conn)
}
