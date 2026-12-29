mod analysis;
mod conversion_hub;
mod converters;
mod models;

#[derive(serde::Serialize)]
struct AnalysisResult {
    file: analysis::FileInfo,
    conversion_options: Vec<models::ConversionOption>,
}

#[tauri::command]
fn analyze_file(path: String) -> Result<AnalysisResult, String> {
    let (file, header) = analysis::analyze_file(&path)?;
    let options = conversion_hub::supported_conversions(&header);

    println!("File name: {}", file.name);
    println!("File path: {}", file.path);
    println!("File size: {} bytes", file.size);
    println!("File extension: {}", file.extension);
    println!("MIME type: {}", file.mime_type);
    println!("Conversion options: {:?}", options);

    Ok(AnalysisResult {
        file,
        conversion_options: options,
    })
}

#[tauri::command]
async fn convert_file(
    settings: models::ConversionSettings
) -> Result<models::ConversionResult, String> {

    tauri::async_runtime::spawn_blocking(move || {
        conversion_hub::convert(&settings)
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
