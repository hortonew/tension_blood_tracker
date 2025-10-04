use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Range {
    pub min: u32,
    pub max: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdealRanges {
    pub systolic_range: Range,
    pub diastolic_range: Range,
    pub pulse_range: Range,
}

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

// Backup specific stripped config (excludes UI-only fields)
#[derive(Debug, Serialize, Deserialize)]
pub struct BackupUserConfig {
    pub height: f32,
    pub height_unit: String,
    pub weight: f32,
    pub weight_unit: String,
    pub age: u32,
    pub gender: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DataBackup {
    pub readings: Vec<Reading>,
    pub config: Option<BackupUserConfig>,
    pub exported_at: DateTime<Utc>,
}

pub fn to_backup_config(config: Option<UserConfig>) -> Option<BackupUserConfig> {
    config.map(|c| BackupUserConfig {
        height: c.height,
        height_unit: c.height_unit,
        weight: c.weight,
        weight_unit: c.weight_unit,
        age: c.age,
        gender: c.gender,
    })
}
