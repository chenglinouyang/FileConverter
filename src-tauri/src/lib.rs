#[tauri::command]
fn analyze_file(name: String, data: Vec<u8>) -> String {
    println!("File name {}", name);
    println!("File size: {} bytes", data.len());

    format!("Received {} ({} bytes)", name, data.len())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![analyze_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

