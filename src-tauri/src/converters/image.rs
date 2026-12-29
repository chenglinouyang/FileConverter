use ::image::{ImageFormat, ImageReader, DynamicImage};
use ::image::codecs::jpeg::JpegEncoder;
use ::image::codecs::png::{PngEncoder, CompressionType, FilterType,};
use ::image::codecs::avif::AvifEncoder;

use std::fs::{self, File};
use std::io::{BufWriter, Write};

use crate::models::{
    ConversionOption,
    ConversionMode,
    ConversionSettings,
    ConversionResult,
    CompressionLevel,
};

fn format_capabilities(
    format:ImageFormat
) -> Option<ConversionOption> {
    if !format.writing_enabled() {
        return None;
    }

    let extension = format.extensions_str()
        .first()
        .copied()?;

    let supported_modes = match format {
        ImageFormat::Jpeg | ImageFormat::Avif => vec![
            ConversionMode::Auto,
            ConversionMode::Lossy,
        ],

        ImageFormat::Png => vec![
            ConversionMode::Auto,
            ConversionMode::Lossless,
        ],

        ImageFormat::WebP => vec![
            ConversionMode::Auto,
            ConversionMode::Lossy,
            ConversionMode::Lossless,
        ],

        _ => vec![
            ConversionMode::Auto,
        ],
    };

    let default_quality = match format {
        ImageFormat::Jpeg | ImageFormat::WebP => Some(85),
        ImageFormat::Avif => Some(80),
        _ => None, 
    };

    let default_speed = match format {
        ImageFormat::Avif => Some(4),
        _ => None,
    };
    
    Some(ConversionOption { 
        target_format: extension,
        supported_modes,
        supports_quality: default_quality.is_some(),
        supports_compression: format == ImageFormat::Png,
        default_quality,
        default_speed,
        supports_target_size: matches!(
            format, 
            ImageFormat::Jpeg |
            ImageFormat::WebP |
            ImageFormat::Avif 
        )
    })
}


pub fn supported_conversions(data: &[u8]) -> Vec<ConversionOption> {
    if let Ok(file_format) = ::image::guess_format(data) {
        if file_format.reading_enabled() {
            return ImageFormat::all()
                .filter_map(format_capabilities)
                .collect();
        }
    }

    vec![]
}

fn verify_lossless(
    original: &DynamicImage,
    output_path: &str,
) -> Result<(), String> {
    //decode the current converted image
    let converted = ImageReader::open(output_path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;
    
    //compared image dimensions
    if original.width() != converted.width() || original.height() != converted.height() {
        return Err("Image dimension have changed".to_string());
    }

    //compared the pixel representations and color depth
    if original.color() != converted.color() {
        return Err("Image color type or color depth has changed".to_string());
    }

    //compared actual decoded pixel data
    if original.as_bytes() != converted.as_bytes() {
        return Err("Pixel data was lost or modified during conversion".to_string());
    }

    Ok(())
}

pub fn convert(
    settings: &ConversionSettings
) -> Result<ConversionResult, String> {
    //Determine the target image format
    let target_format = ImageFormat::from_extension(
        &settings.target_format
    )
    .ok_or("unsupported target image format")?;

    let capabilities = format_capabilities(target_format)
        .ok_or("Target format not supported")?;

    //validate conversion mode
    if !capabilities.supported_modes.contains(&settings.mode) {
        return Err("Unsupported conversion mode".to_string());
    }

    //Validate quality settings
    if let Some(quality) = settings.quality {
        if !capabilities.supports_quality {
            return Err("Quality contorl is not supported for this".to_string());
        }

        if settings.mode == ConversionMode::Lossless {
            return Err("Quality adjustment is not supported in lossless mode".to_string());
        }

        if quality == 0 || quality > 100  {
            return Err("Quality must be between 1 and 100".to_string());
        }
    }

    //Validate compression settings
    if settings.compression.is_some() && !capabilities.supports_compression {
        return Err("Compression control is not supported for this format".to_string())
    };

    //validate encoding speed
    if let Some(speed) = settings.speed {
        if capabilities.default_speed.is_none() {
            return Err("Encoding speed control is not supported for this format".to_string());
        }
        if speed == 0 || speed > 10 {
            return Err("Encoding speed must be between 1 and 10".to_string());
        }
    }

    //validate target file size
    if let Some(target_size) = settings.target_size_bytes {
        if !capabilities.supports_target_size {
            return Err("Target file size is not supported for this format".to_string());
        }

        if settings.mode == ConversionMode::Lossless {
            return Err("Target size compression is not supported in lossless mode".to_string());
        }

        if target_size == 0 {
            return Err("Target file size must be greater than zero".to_string());
        }
    }

    // read and decode the original image
    let img = ImageReader::open(&settings.input_path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;

    //search for an encoded image within the target size
    let target_bytes = match settings.target_size_bytes {
        Some(target_size) => {
            let max_quality = settings.quality.unwrap_or(100);
            let speed = settings.speed.unwrap_or(4);

            Some(encode_to_target_size(
                &img, 
                target_format,
                target_size,
                max_quality,
                speed,
            )?)
        }

        None => None,
    };

    //create output file without overwritting original file
    let output_file = File::options()
        .write(true)
        .create_new(true)
        .open(&settings.output_path)
        .map_err(|e| e.to_string())?;

    let mut writer = BufWriter::new(output_file);

    //Encode into the target format
    let result: Result<(), String> = if let Some(bytes) = target_bytes {

        //image already encoded to target size
        writer.write_all(&bytes).map_err(|e| e.to_string())
    } else {

            match target_format {
            //JPEG quality control
            ImageFormat::Jpeg => {
                encode_with_quality(
                    &img,
                    &mut writer,
                    target_format,
                    settings.quality.unwrap_or(85),
                    4,
                )
            }

            //PNG compression control
            ImageFormat::Png => {
                match settings.compression {
                    Some(level) => {
                        let compression = match level {
                            CompressionLevel::Fast => CompressionType::Fast,
                            CompressionLevel::Standard => CompressionType::Default,
                            CompressionLevel::Best => CompressionType::Best,
                        };

                        let encoder = PngEncoder::new_with_quality(&mut writer, compression, FilterType::Adaptive,);

                        img.write_with_encoder(encoder).map_err(|e| e.to_string())
                    }

                    None => img.write_to(&mut writer, target_format).map_err(|e| e.to_string()),
                }
            }

            //WebP lossy and lossless encoding
            ImageFormat::WebP => {
                let use_lossy = settings.mode == ConversionMode::Lossy || (settings.mode == ConversionMode::Auto && settings.quality.is_some());

                if use_lossy {
                    encode_with_quality(
                        &img,
                        &mut writer,
                        target_format,
                        settings.quality.unwrap_or(85),
                        4,
                    )
                } else {
                    img.write_to(&mut writer, target_format).map_err(|e| e.to_string())
                }
            }

            //AVIF quality and speed control
            ImageFormat::Avif => {
                encode_with_quality(
                    &img,
                    &mut writer,
                    target_format,
                    settings.quality.unwrap_or(80),
                    settings.speed.unwrap_or(4),
                )
            }

            //all other supported img formats
            _ => img.write_to(&mut writer, target_format).map_err(|e| e.to_string()),
        }
    };

    //handle encoding and writing errors
    let result = result.and_then(|_| writer.flush().map_err(|e| e.to_string()));

    drop(writer);

    //verify pixel preservation if lossless mode was requested

    let result = result.and_then(|_| {
        if settings.mode == ConversionMode::Lossless {
            verify_lossless(
                &img,
                &settings.output_path
            )?;
        }
        Ok(())
    });
    
    //remove output file if converison or vertification fails. 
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

fn encode_lossy_webp(
    img: &DynamicImage,
    writer: &mut impl Write,
    quality: u8,
) -> Result<(), String> {
    //validiating image dimension
    if img.width() == 0 || img.height() == 0 || img.width() > 16383 || img.height() > 16383
    {
        return Err("Unsupported WebP image dimensions".to_string());
    }
    //convert to 8-bit RGBA pixels
    let rgba = img.to_rgba8();

    //create WebP encoder
    let encoder = ::webp::Encoder::from_rgba(
        rgba.as_raw(),
        rgba.width(),
        rgba.height(),
    );

    //lossy webp encoding
    let encoded = encoder
        .encode_simple(false, quality as f32)
        .map_err(|e| format!("WebP encoding failed: {:?}", e))?;

    //write encoded data to the ouput file
    writer.write_all(&encoded).map_err(|e| e.to_string())?;

    Ok(())
} 

fn encode_with_quality(
    img: &DynamicImage, 
    writer: &mut impl Write, 
    format: ImageFormat, 
    quality: u8,
    speed: u8,
) -> Result<(), String> {
    match format {
        ImageFormat::Jpeg => {
            let mut encoder = JpegEncoder::new_with_quality(writer, quality);
            encoder.encode_image(&img.to_rgb8()).map_err(|e| e.to_string())
        }

        ImageFormat::WebP => {
            encode_lossy_webp(img, writer, quality,)
        }

        ImageFormat::Avif => {
            let encoder = AvifEncoder::new_with_speed_quality(writer, speed, quality);
            img.write_with_encoder(encoder).map_err(|e| e.to_string())
        }

        _ => Err("Quality-based encoding is not supported".to_string()),
    }
}

fn encode_to_target_size(
    img: &DynamicImage,
    format: ImageFormat,
    target_size: u64,
    max_quality: u8,
    speed: u8,
) -> Result<Vec<u8>, String> {
    //trying the highest permitted quality 
    let mut buffer = Vec::new();

    encode_with_quality(
        img, 
        &mut buffer, 
        format,
        max_quality,
        speed,
    )?;

    if buffer.len() as u64 <= target_size {
        return Ok(buffer);
    }

    drop(buffer);

    //binary search (to find the closest possible options to the wanted quality)
    let mut low: u8 = 1; 
    let mut high: u8 = max_quality - 1;

    let mut best_result: Option<Vec<u8>> = None; 

    while low <= high {
        let quality = low + (high - low) / 2;
        let mut buffer = Vec::new();

        encode_with_quality(
            img, 
            &mut buffer, 
            format,
            quality,
            speed,
        )?;

        let size = buffer.len() as u64;

        println!("Quality: {}, Size: {} bytes, Target: {} bytes", quality, size, target_size,);

        if size <= target_size {
            //this results fits within the requested size
            best_result = Some(buffer);   

            //higher quality
            low = quality + 1;
        } else {
            //lower quality 
            high = quality - 1;
        }
    }
    best_result.ok_or_else(|| {
        format!("Could not achieve {} bytes using quality adjustment alone", target_size)
    })
}