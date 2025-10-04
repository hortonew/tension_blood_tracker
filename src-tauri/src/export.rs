use chrono::Utc;
use log::info;
use std::fs::File;
use std::path::PathBuf;
use tauri::State;

use crate::db::AppState;
use crate::readings::get_all_readings;
use tauri::Manager; // for app.path() methods

#[tauri::command]
pub async fn export_to_csv(state: State<'_, AppState>, file_path: String) -> Result<String, String> {
    let readings = get_all_readings(state)?;
    let file = File::create(&file_path).map_err(|e| format!("Failed to create file at '{}': {}.", file_path, e))?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record(["Date & Time", "Systolic (mmHg)", "Diastolic (mmHg)", "Heart Rate (bpm)", "Note"])
        .map_err(|e| format!("Failed to write CSV header: {}", e))?;
    for r in &readings {
        let time = r.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();
        wtr.write_record(&[
            time,
            r.systolic.to_string(),
            r.diastolic.to_string(),
            r.pulse.to_string(),
            r.note.as_ref().unwrap_or(&String::new()).clone(),
        ])
        .map_err(|e| format!("Failed to write CSV record: {}", e))?;
    }
    wtr.flush().map_err(|e| format!("Failed to flush CSV: {}", e))?;
    Ok(format!(
        "Successfully exported {} readings to CSV at: {}",
        readings.len(),
        file_path
    ))
}

#[tauri::command]
pub async fn export_to_csv_android(app: tauri::AppHandle, state: State<'_, AppState>, file_name: String) -> Result<String, String> {
    let readings = get_all_readings(state)?;
    let download_dir = {
        let candidates: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("/storage/emulated/0/Download")),
            Some(PathBuf::from("/storage/emulated/0/Downloads")),
            app.path().download_dir().ok(),
        ];
        let mut selected = None;
        for path in candidates.into_iter().flatten() {
            if std::fs::create_dir_all(&path).is_ok() {
                let test = path.join(".test_write");
                if std::fs::write(&test, b"test").is_ok() {
                    let _ = std::fs::remove_file(&test);
                    info!("CSV: Using writable directory: {:?}", path);
                    selected = Some(path);
                    break;
                }
            }
        }
        selected.unwrap_or_else(|| {
            let app_dir = app.path().app_data_dir().expect("Failed to get app data directory");
            info!("CSV: No public Download accessible, using app data dir: {:?}", app_dir);
            app_dir
        })
    };
    std::fs::create_dir_all(&download_dir).map_err(|e| format!("Failed to create directory {:?}: {}", download_dir, e))?;
    let file_path = download_dir.join(&file_name);
    let file = File::create(&file_path).map_err(|e| format!("Failed to create file at '{}': {}", file_path.display(), e))?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record(["Date & Time", "Systolic (mmHg)", "Diastolic (mmHg)", "Heart Rate (bpm)", "Note"])
        .map_err(|e| format!("Failed to write CSV header: {}", e))?;
    for r in &readings {
        let time = r.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();
        wtr.write_record(&[
            time,
            r.systolic.to_string(),
            r.diastolic.to_string(),
            r.pulse.to_string(),
            r.note.as_ref().unwrap_or(&String::new()).clone(),
        ])
        .map_err(|e| format!("Failed to write CSV record: {}", e))?;
    }
    wtr.flush().map_err(|e| format!("Failed to flush CSV: {}", e))?;
    Ok(format!(
        "✓ Exported {} readings\n\nFile saved: {}\n\nFull path:\n{}",
        readings.len(),
        file_name,
        file_path.display()
    ))
}

#[tauri::command]
pub async fn export_to_pdf(state: State<'_, AppState>, file_path: String) -> Result<String, String> {
    use printpdf::*;
    let readings = get_all_readings(state)?;
    let (doc, page1, layer1) = PdfDocument::new("Blood Pressure Readings", Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page1).get_layer(layer1);
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Font error: {}", e))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Font error: {}", e))?;
    layer.use_text("Blood Pressure Export Report", 24.0, Mm(20.0), Mm(270.0), &font_bold);
    layer.use_text(
        format!("Generated: {}", Utc::now().format("%Y-%m-%d %H:%M:%S")),
        12.0,
        Mm(20.0),
        Mm(260.0),
        &font,
    );
    let mut y = 240.0;
    layer.use_text("Summary Statistics", 16.0, Mm(20.0), Mm(y), &font_bold);
    y -= 10.0;
    if !readings.is_empty() {
        let avg_sys: f32 = readings.iter().map(|r| r.systolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_dia: f32 = readings.iter().map(|r| r.diastolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_pulse: f32 = readings.iter().map(|r| r.pulse as f32).sum::<f32>() / readings.len() as f32;
        layer.use_text(format!("Total Readings: {}", readings.len()), 12.0, Mm(20.0), Mm(y), &font);
        y -= 6.0;
        layer.use_text(
            format!("Average Blood Pressure: {:.0}/{:.0} mmHg", avg_sys, avg_dia),
            12.0,
            Mm(20.0),
            Mm(y),
            &font,
        );
        y -= 6.0;
        layer.use_text(format!("Average Heart Rate: {:.0} bpm", avg_pulse), 12.0, Mm(20.0), Mm(y), &font);
        y -= 15.0;
    }
    layer.use_text("Recent Readings (Last 25)", 16.0, Mm(20.0), Mm(y), &font_bold);
    y -= 10.0;
    layer.use_text("Date & Time", 10.0, Mm(20.0), Mm(y), &font_bold);
    layer.use_text("BP (Sys/Dia)", 10.0, Mm(70.0), Mm(y), &font_bold);
    layer.use_text("Heart Rate", 10.0, Mm(120.0), Mm(y), &font_bold);
    layer.use_text("Note", 10.0, Mm(160.0), Mm(y), &font_bold);
    y -= 6.0;
    for reading in readings.iter().take(25) {
        if y < 30.0 {
            break;
        }
        let time = reading.timestamp.format("%Y-%m-%d %H:%M").to_string();
        layer.use_text(&time, 9.0, Mm(20.0), Mm(y), &font);
        layer.use_text(format!("{}/{}", reading.systolic, reading.diastolic), 9.0, Mm(70.0), Mm(y), &font);
        layer.use_text(format!("{} bpm", reading.pulse), 9.0, Mm(120.0), Mm(y), &font);
        if let Some(note) = &reading.note {
            let truncated = if note.len() > 20 {
                format!("{}...", &note[..17])
            } else {
                note.clone()
            };
            layer.use_text(&truncated, 8.0, Mm(160.0), Mm(y), &font);
        }
        y -= 5.0;
    }
    doc.save(&mut std::io::BufWriter::new(
        File::create(&file_path).map_err(|e| format!("Failed to create PDF file: {}", e))?,
    ))
    .map_err(|e| format!("Failed to save PDF: {}", e))?;
    Ok(format!("Successfully exported {} readings", readings.len()))
}

#[tauri::command]
pub async fn export_to_pdf_android(app: tauri::AppHandle, state: State<'_, AppState>, file_name: String) -> Result<String, String> {
    use printpdf::*;
    let readings = get_all_readings(state)?;
    let download_dir = {
        let candidates: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("/storage/emulated/0/Download")),
            Some(PathBuf::from("/storage/emulated/0/Downloads")),
            app.path().download_dir().ok(),
        ];
        let mut selected = None;
        for path in candidates.into_iter().flatten() {
            if std::fs::create_dir_all(&path).is_ok() {
                let test = path.join(".test_write");
                if std::fs::write(&test, b"test").is_ok() {
                    let _ = std::fs::remove_file(&test);
                    log::info!("PDF: Using writable directory: {:?}", path);
                    selected = Some(path);
                    break;
                }
            }
        }
        selected.unwrap_or_else(|| {
            let app_dir = app.path().app_data_dir().expect("Failed to get app data directory");
            log::info!("PDF: No public Download accessible, using app data dir: {:?}", app_dir);
            app_dir
        })
    };
    std::fs::create_dir_all(&download_dir).map_err(|e| format!("Failed to create directory {:?}: {}", download_dir, e))?;
    let file_path = download_dir.join(&file_name);
    let (doc, page1, layer1) = PdfDocument::new("Blood Pressure Readings", Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page1).get_layer(layer1);
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Font error: {}", e))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Font error: {}", e))?;
    layer.use_text("Blood Pressure Export Report", 24.0, Mm(20.0), Mm(270.0), &font_bold);
    layer.use_text(
        format!("Generated: {}", Utc::now().format("%Y-%m-%d %H:%M:%S")),
        12.0,
        Mm(20.0),
        Mm(260.0),
        &font,
    );
    let mut y = 240.0;
    layer.use_text("Summary Statistics", 16.0, Mm(20.0), Mm(y), &font_bold);
    y -= 10.0;
    if !readings.is_empty() {
        let avg_sys: f32 = readings.iter().map(|r| r.systolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_dia: f32 = readings.iter().map(|r| r.diastolic as f32).sum::<f32>() / readings.len() as f32;
        let avg_pulse: f32 = readings.iter().map(|r| r.pulse as f32).sum::<f32>() / readings.len() as f32;
        layer.use_text(format!("Total Readings: {}", readings.len()), 12.0, Mm(20.0), Mm(y), &font);
        y -= 6.0;
        layer.use_text(
            format!("Average Blood Pressure: {:.0}/{:.0} mmHg", avg_sys, avg_dia),
            12.0,
            Mm(20.0),
            Mm(y),
            &font,
        );
        y -= 6.0;
        layer.use_text(format!("Average Heart Rate: {:.0} bpm", avg_pulse), 12.0, Mm(20.0), Mm(y), &font);
        y -= 15.0;
    }
    layer.use_text("Recent Readings (Last 25)", 16.0, Mm(20.0), Mm(y), &font_bold);
    y -= 10.0;
    layer.use_text("Date & Time", 10.0, Mm(20.0), Mm(y), &font_bold);
    layer.use_text("BP (Sys/Dia)", 10.0, Mm(70.0), Mm(y), &font_bold);
    layer.use_text("Heart Rate", 10.0, Mm(120.0), Mm(y), &font_bold);
    layer.use_text("Note", 10.0, Mm(160.0), Mm(y), &font_bold);
    y -= 6.0;
    for r in readings.iter().take(25) {
        if y < 30.0 {
            break;
        }
        let time = r.timestamp.format("%Y-%m-%d %H:%M").to_string();
        layer.use_text(&time, 9.0, Mm(20.0), Mm(y), &font);
        layer.use_text(format!("{}/{}", r.systolic, r.diastolic), 9.0, Mm(70.0), Mm(y), &font);
        layer.use_text(format!("{} bpm", r.pulse), 9.0, Mm(120.0), Mm(y), &font);
        if let Some(note) = &r.note {
            let truncated = if note.len() > 20 {
                format!("{}...", &note[..17])
            } else {
                note.clone()
            };
            layer.use_text(&truncated, 8.0, Mm(160.0), Mm(y), &font);
        }
        y -= 5.0;
    }
    doc.save(&mut std::io::BufWriter::new(
        File::create(&file_path).map_err(|e| format!("Failed to create PDF at '{}': {}", file_path.display(), e))?,
    ))
    .map_err(|e| format!("Failed to save PDF: {}", e))?;
    Ok(format!(
        "✓ Exported PDF with {} readings\n\nFile saved: {}\n\nFull path:\n{}",
        readings.len(),
        file_name,
        file_path.display()
    ))
}
