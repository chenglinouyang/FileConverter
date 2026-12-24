//Purpose: Identifying and extracting information about the file(s) that is drag into the text. Extracts information such as file extension, MIME type, file sizes, image dimension, page counts (pdf), video duration, audio bitrate...

#[derive(serde::Serialize)]
pub struct FileInfo {
    pub name: String, 
    pub size: usize, 
    pub extension: String, 
    pub mime_type: String, 
}

pub fn analyze_file(name: String, data: &[u8]) -> FileInfo {
    match infer::get(data) {
        Some(kind) => FileInfo {
            name, 
            size: data.len(),
            extension: kind.extension().to_string(),
            mime_type: kind.mime_type().to_string(),
        },
    
        None => FileInfo {
            name, 
            size: data.len(),
            extension: "Unknown".to_string(),
            mime_type: "Unknown".to_string(),
        },
    }
}