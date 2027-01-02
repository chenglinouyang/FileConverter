// Purpose: Defines the shared data structures and enumerations that are used throughout the file conversion system

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConversionMode {
    Auto,
    Lossy,
    Lossless,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompressionLevel {
    Fast,
    Standard,
    Best,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum ResizeFilter {
    Nearest, 
    Triangle,
    CatmullRom,
    Gaussian,
    Lanczos3,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImageColorType {
    L8,
    La8,
    Rgb8,
    Rgba8,
    L16,
    La16,
    Rgb16,
    Rgba16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResizeSettings {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub percent: Option<u16>,
    pub keep_aspect_ratio: bool,
    pub filter: Option<ResizeFilter>,
}


#[derive(Debug, Serialize)]
pub struct ConversionOption {
    pub target_format: &'static str,
    pub supported_modes: Vec<ConversionMode>,
    pub supports_quality: bool,
    pub supports_compression: bool,
    pub default_quality: Option<u8>,
    pub default_speed: Option<u8>,
    pub supports_target_size: bool,
    pub supports_resize: bool,
    pub supported_color_types: Vec<ImageColorType>,
    pub supports_background: bool,
    pub background_on_auto_color: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConversionSettings {
    pub input_path: String,
    pub output_path: String,
    pub target_format: String,
    pub mode: ConversionMode,
    pub quality: Option<u8>,
    pub compression: Option<CompressionLevel>,
    pub speed: Option<u8>,
    pub target_size_bytes: Option<u64>,
    pub resize: Option<ResizeSettings>,

    #[serde(default)]
    pub allow_auto_resize:bool,

    pub color_type: Option<ImageColorType>,
    pub background_color: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConversionResult {
    pub output_path: String,
    pub output_size: u64,
    pub output_format: String,
    pub output_width: u32,
    pub output_height: u32,
}

#[derive(Debug, Serialize)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub megapixels: f64,
    pub aspect_ratio: String,
    pub color_type: String,
    pub channels: u8,
    pub bits_per_channel: u16,
    pub bits_per_pixel: u16,
    pub has_alpha: bool,
}