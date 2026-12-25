// Shared conversion settngs 

#[derive(serde::Serialize)]
pub struct ConversionOption {
    pub extension: String, 
    pub engine: String, 
    pub supports_lossless: bool, 
    pub supports_lossy: bool,
    pub supports_quality: bool,
    pub supports_resize: bool,
}

#[derive(serde::Serialize)]
pub struct ConversionSettings {
    pub output_format: String, 
    pub lossless: Option<bool>, 
    pub quality: Option<u8>, 
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub bitrate: Option<u32>,
}

