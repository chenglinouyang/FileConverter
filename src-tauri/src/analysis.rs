//Purpose: Identifying and extracting information about the file(s) that is drag into the text. Extracts information such as file extension, MIME type, file sizes, image dimension, page counts (pdf), video duration, audio bitrate...

use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use ::image::{ImageReader, ImageDecoder};
use crate::models::ImageInfo;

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
        Some(kind) => (kind.extension().to_string(), kind.mime_type().to_string()),

        None => ("Unknown".to_string(), "Unknown".to_string()),
    };

    let info = FileInfo {
        name,
        path: path.to_string(),
        size,
        extension,
        mime_type,
    };

    Ok((info, header))
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let remainder = a % b;

        a = b;
        b = remainder;
    }
    a
}

fn calculate_aspect_ratio(width: u32, height: u32,) -> String {
    if width == 0 || height == 0 {
        return "Unknown".to_string();
    }

    let divisor = gcd(width, height);

    format!("{}:{}", width/divisor, height/divisor)
}

pub fn analyze_image(path: &str, data: &[u8],) -> Result<Option<ImageInfo>, String> {
    //determine whether the file is a supported image
    let format = match ::image::guess_format(data) {
        Ok(format) if format.reading_enabled() => format, 

        _ => return Ok(None),
    };

    //open image and initialize its decoder. 
    let mut reader = ImageReader::open(path).map_err(|e| e.to_string())?;

    reader.set_format(format);

    let decoder = reader.into_decoder().map_err(|e| e.to_string())?;

    //retrieve image dimension and color info
    let (width, height) = decoder.dimensions();
    let color = decoder.color_type();
    let channels = color.channel_count();
    let bits_per_pixel = color.bits_per_pixel();
    let bits_per_channel = bits_per_pixel / u16::from(channels);

    //megapixel calculation
    let megapixels = (width as f64 * height as f64) / 1_000_000.0;

    Ok(Some(ImageInfo{
        width, 
        height,
        megapixels,

        aspect_ratio: calculate_aspect_ratio(width, height,),
        color_type: format!("{:?}", color),
        channels,
        bits_per_channel,
        bits_per_pixel,
        has_alpha: color.has_alpha(),
    }))
}