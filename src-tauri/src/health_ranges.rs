use tauri::State;

use crate::config::get_config;
use crate::db::AppState;
use crate::models::{IdealRanges, Range};

/// Get ideal blood pressure and pulse ranges based on age and gender
/// Based on 2025 medical guidelines from AHA/ACC
#[tauri::command]
pub fn get_ideal_ranges(state: State<AppState>) -> Result<IdealRanges, String> {
    // Try to get user config for personalized ranges
    let config = get_config(state)?;

    let (age, gender) = if let Some(cfg) = config {
        (cfg.age, cfg.gender)
    } else {
        // Default values if no config exists
        (30, "male".to_string())
    };

    Ok(calculate_ideal_ranges(age, &gender))
}

/// Calculate ideal ranges based on age and gender
/// Updated for 2025 medical guidelines
fn calculate_ideal_ranges(age: u32, gender: &str) -> IdealRanges {
    // Based on 2024-2025 AHA/ACC Guidelines:
    // - Normal: <120/<80
    // - Elevated: 120-129/<80
    // - Stage 1 Hypertension: 130-139/80-89
    // - Stage 2 Hypertension: ≥140/≥90

    let (systolic_range, diastolic_range) = if age >= 65 {
        // Older adults (65+)
        // Target can be slightly higher to reduce fall risk
        // Latest research suggests <130/80 for most, but <140/90 acceptable for frail elderly
        (Range { min: 90, max: 130 }, Range { min: 60, max: 80 })
    } else if age >= 40 {
        // Middle-aged adults (40-64)
        // Standard adult ranges, stricter to prevent cardiovascular disease
        (Range { min: 90, max: 120 }, Range { min: 60, max: 80 })
    } else if age >= 18 {
        // Young adults (18-39)
        // Optimal ranges for long-term health
        (Range { min: 90, max: 120 }, Range { min: 60, max: 80 })
    } else {
        // Under 18 (shouldn't normally occur, but fallback)
        (Range { min: 90, max: 120 }, Range { min: 60, max: 75 })
    };

    // Pulse (heart rate) ranges
    // Updated based on recent research showing optimal resting HR is lower than previously thought
    let pulse_range = match (age, gender.to_lowercase().as_str()) {
        // Athletes and very fit individuals: 40-60 bpm
        // General healthy adults: 60-100 bpm (AHA standard)
        // New research suggests 60-80 is more ideal for longevity
        (18..=39, "female") => Range { min: 60, max: 85 }, // Women tend slightly higher
        (18..=39, "male") => Range { min: 55, max: 80 },   // Men tend slightly lower

        (40..=64, "female") => Range { min: 60, max: 90 },
        (40..=64, "male") => Range { min: 58, max: 85 },

        (65.., "female") => Range { min: 60, max: 95 }, // Slightly higher acceptable for elderly
        (65.., "male") => Range { min: 60, max: 90 },

        _ => Range { min: 60, max: 100 }, // Default fallback
    };

    IdealRanges {
        systolic_range,
        diastolic_range,
        pulse_range,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_young_adult_male() {
        let ranges = calculate_ideal_ranges(25, "male");
        assert_eq!(ranges.systolic_range.min, 90);
        assert_eq!(ranges.systolic_range.max, 120);
        assert_eq!(ranges.pulse_range.min, 55);
        assert_eq!(ranges.pulse_range.max, 80);
    }

    #[test]
    fn test_older_adult_female() {
        let ranges = calculate_ideal_ranges(70, "female");
        assert_eq!(ranges.systolic_range.min, 90);
        assert_eq!(ranges.systolic_range.max, 130);
        assert_eq!(ranges.pulse_range.min, 60);
        assert_eq!(ranges.pulse_range.max, 95);
    }

    #[test]
    fn test_middle_aged() {
        let ranges = calculate_ideal_ranges(50, "male");
        assert_eq!(ranges.systolic_range.max, 120);
        assert_eq!(ranges.diastolic_range.max, 80);
    }
}
