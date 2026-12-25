//Purpose: Identifying and extracting information about the file(s) that is drag into the text. Extracts information such as file extension, MIME type, file sizes, image dimension, page counts (pdf), video duration, audio bitrate...

use std::path::Path;
use std::fs;
use std::fs::File;
use std::io::Read;

#[derive(serde::Serialize)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub extension: String,
    pub mime_type: String,
}

pub fn analyze_file(path: &str) -> Result<(FileInfo, Vec<u8>), String> {
    let file_path = Path::new(path);

    //retrieve file metadata
    let metadata = fs::metadata(file_path).map_err(|e| e.to_string())?;

    //ensuring that the path is actually a file
    if !metadata.is_file() {
        return Err("The selected path is not a file".to_string());
    }

    //extract file name
    let name = file_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid file name")?
        .to_string();

    //retrieve actual file size
    let size = metadata.len();

    //open the file
    let file = File::open(file_path).map_err(|e| e.to_string())?;

    //read up to the first 8192 bytes
    let mut header = Vec::new();

    file.take(8192)
        .read_to_end(&mut header)
        .map_err(|e| e.to_string())?;

    //Detect file type using its contents
    let (extension, mime_type) = match infer::get(&header) {
        Some(kind) => (
            kind.extension().to_string(),
            kind.mime_type().to_string(),
        ),

        None => (
            "Unknown".to_string(),
            "Unknown".to_string(),
        ),
    };

    let info = FileInfo{
        name, 
        path: path.to_string(),
        size, 
        extension,
        mime_type,
    };

    Ok((info, header))
}
