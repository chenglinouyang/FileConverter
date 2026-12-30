mod analysis;
mod conversion_hub;
mod converters;
mod models;

use tauri::{AppHandle, Emitter};

#[derive(serde::Serialize)]
struct AnalysisResult {
    file: analysis::FileInfo,
    conversion_options: Vec<models::ConversionOption>,
    image_info: Option<models::ImageInfo>,
}

#[tauri::command]
async fn analyze_file(path: String) -> Result<AnalysisResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        //general file info
        let (file, data) = analysis::analyze_file(&path)?;

        //img-specific info
        let image_info = analysis::analyze_image(&path, &data)?;

        //supported conversion options
        let conversion_options = conversion_hub::supported_conversions(&data);

        Ok(AnalysisResult {
            file,
            conversion_options,
            image_info,
        })
    })
    .await
    .map_err(|e| format!("Analysis task failed: {}", e))? 
}

#[tauri::command]
async fn convert_file(
    app: AppHandle,
    settings: models::ConversionSettings
) -> Result<models::ConversionResult, String> {

    tauri::async_runtime::spawn_blocking(move || {

        let report = |message: &str| {
            if let Err(error) = app.emit(
                "conversion-progress", message,
            ) {
                eprintln!("Failed to send progress: {}", error);
            }
        };

        report("Preparing conversion...");

        conversion_hub::convert(&settings, &report)
    })
    .await
    .map_err(|e| format!("Conversion task failed: {}", e))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![analyze_file, convert_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
