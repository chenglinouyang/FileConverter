//Determine what the file(s) can be converted into.

use crate::converters;
use crate::models::{ConversionMode, ConversionOption, ConversionSettings, ConversionResult};

pub fn supported_conversions(data: &[u8]) -> Vec<ConversionOption> {
    let mut formats = Vec::new();

    formats.extend(converters::image::supported_conversions(data));

    formats.sort_unstable();
    formats.dedup();

    let mut options = Vec::new();

    for format in formats {
        options.push(ConversionOption {
            target_format: format,
            supported_modes: vec![ConversionMode::Auto],
            supports_quality: matches!(format, "jpg" | "jpeg"),
        });
    }

    options
}

pub fn convert(
    settings: &ConversionSettings
) -> Result<ConversionResult, String> {
    converters::image::convert(settings)
}
