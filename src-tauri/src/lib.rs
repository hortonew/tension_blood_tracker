pub mod backup;
pub mod config;
pub mod db;
pub mod export;
pub mod health_ranges;
pub mod models;
pub mod readings;

pub use backup::*;
pub use config::*;
pub use db::{AppState, init_database};
pub use export::*;
pub use health_ranges::*;
pub use models::{IdealRanges, Reading, UserConfig};
pub use readings::*;
use tauri::Manager; // bring trait for app.manage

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
            get_ideal_ranges,
            export_to_csv,
            export_to_pdf,
            export_to_csv_android,
            export_to_pdf_android,
            export_data,
            export_data_android,
            import_data,
            import_data_android,
        ])
        .setup(|app| {
            let conn = init_database(app.handle()).expect("Failed to initialize database");
            app.manage(AppState {
                db: std::sync::Mutex::new(conn),
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
