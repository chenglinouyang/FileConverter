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

#[derive(Debug, Serialize)]
pub struct ConversionOption {
    pub target_format: &'static str,
    pub supported_modes: Vec<ConversionMode>,
    pub supports_quality: bool,
    pub supports_compression: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConversionSettings {
    pub input_path: String,
    pub output_path: String,
    pub target_format: String,
    pub mode: ConversionMode,
    pub quality: Option<u8>,
    pub compression: Option<CompressionLevel>,
}

#[derive(Debug, Serialize)]
pub struct ConversionResult {
    pub output_path: String,
    pub output_size: u64,
    pub output_format: String,
}
