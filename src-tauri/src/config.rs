use rusqlite::params;
use tauri::State;

use crate::db::AppState;
use crate::models::UserConfig;

#[tauri::command]
pub fn save_config(state: State<AppState>, config: UserConfig) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.execute(
        "INSERT OR REPLACE INTO user_config (id, height, height_unit, weight, weight_unit, age, gender, show_ideal_ranges) \
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            config.height,
            &config.height_unit,
            config.weight,
            &config.weight_unit,
            config.age,
            &config.gender,
            config.show_ideal_ranges as i32
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> Result<Option<UserConfig>, String> {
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
