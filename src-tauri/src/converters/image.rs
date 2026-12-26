use ::image::{ImageFormat, ImageReader};
use ::image::codecs::jpeg::JpegEncoder;

use std::fs::{self, File};
use std::io::{BufWriter, Write};

use crate::models::{
    ConversionMode,
    ConversionSettings,
    ConversionResult,
};

pub fn supported_conversions(data: &[u8]) -> Vec<&'static str> {
    if let Ok(file_format) = ::image::guess_format(data) {
        if file_format.reading_enabled() {
            return ImageFormat::all()
                .filter(|format| format.writing_enabled())
                .filter_map(|format| format.extensions_str().first().copied())
                .collect();
        }
    }

    vec![]
}

pub fn convert(
    settings: &ConversionSettings
) -> Result<ConversionResult, String> {
    //Determine the target image format. 
    let target_format = ImageFormat::from_extension(&settings.target_format)
        .ok_or("Target format not supported")?;

    //Check if encoding is supportd
    if !target_format.writing_enabled() {
        return Err("Image encoding is not supported".to_string());
    }

    //Only auto mode is being implemented
    if !matches!(settings.mode, ConversionMode::Auto) {
        return Err("Conversion mode is not implemented yet".to_string());
    }

    //Validate quality settings
    if let Some(quality) = settings.quality {
        if quality == 0 || quality > 100 {
            return Err("Quality must be in the range of 1-100".to_string());
        }

        if target_format != ImageFormat::Jpeg {
            return Err("Quality control is currently only support for JPEG (version 1)".to_string());
        }
    }

    // read and decode the original image
    let img = ImageReader::open(&settings.input_path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;

    //create output file without overwritting original file
    let output_file = File::options()
        .write(true)
        .create_new(true)
        .open(&settings.output_path)
        .map_err(|e| e.to_string())?;

    let mut writer = BufWriter::new(output_file);

    //Encode into the target format
    let result = match target_format {
        ImageFormat::Jpeg => {
            let quality = settings.quality.unwrap_or(85);

            let mut encoder = JpegEncoder::new_with_quality(&mut writer, quality);
            
            encoder.encode_image(&img.to_rgb8())
        }

        _ => img.write_to(&mut writer, target_format),
    };

    //handle encoding and writing errors
    let result = result
        .map_err(|e| e.to_string())
        .and_then(|_| writer.flush().map_err(|e| e.to_string()));

    drop(writer);

    if let Err(error) = result {
        //remove incomplete output file(s)
        let _ = fs::remove_file(&settings.output_path);
        return Err(error);
    }

    //Retrieve output file size
    let output_size = fs::metadata(&settings.output_path)
        .map_err(|e| e.to_string())?
        .len();

    //Return conversion information
    Ok(ConversionResult {
        output_path: settings.output_path.clone(),
        output_size,
        output_format: settings.target_format.clone(),
    })
}