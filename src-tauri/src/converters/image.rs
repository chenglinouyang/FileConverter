use ::image::{ImageFormat, ImageReader, DynamicImage};
use ::image::codecs::jpeg::JpegEncoder;
use ::image::codecs::png::{PngEncoder, CompressionType, FilterType,};
use ::image::codecs::avif::AvifEncoder;
use ::image::imageops::FilterType as ResizeFilterType;
use ::image::ImageEncoder;
use ::image::{ImageBuffer, Rgb};

use std::fs::{self, File};
use std::io::{BufWriter, Write};

use crate::models::{
    ConversionOption,
    ConversionMode,
    ConversionSettings,
    ConversionResult,
    CompressionLevel,
    ResizeSettings,
    ResizeFilter,
    ImageColorType,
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

    let supported_color_types = match format {
        ImageFormat::Png => vec![
            ImageColorType::L8,
            ImageColorType::La8,
            ImageColorType::Rgb8,
            ImageColorType::Rgba8,
            ImageColorType::L16,
            ImageColorType::La16,
            ImageColorType::Rgb16,
            ImageColorType::Rgba16,
        ],

        ImageFormat::Jpeg => vec! [
            ImageColorType::L8,
            ImageColorType::Rgb8,
        ],

        _ => vec! [],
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
        ),
        supports_resize: true,
        supported_color_types,
        supports_background: matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg
        ),
        background_on_auto_color: format == ImageFormat::Jpeg,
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
    settings: &ConversionSettings,
    report: &dyn Fn(&str),
) -> Result<ConversionResult, String> {
    //Determine the target image format
    report("Validating conversion settings...");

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

    //validate resizing availability
    if settings.resize.is_some() {
        if !capabilities.supports_resize {
            return Err("Resizing is not supported for this format".to_string());
        }

        if settings.mode == ConversionMode::Lossless {
            return Err("Resizing is not supported in lossless mode".to_string());
        }
    }

    //validate automatic resizing
    if settings.allow_auto_resize {
        if !capabilities.supports_resize || !capabilities.supports_target_size
        {
            return Err("Automatic resizing is not supported for this format".to_string());
        }
    
        if settings.target_size_bytes.is_none() {
            return Err("Automatic resizing requires a target file size".to_string());
        }
        if settings.mode == ConversionMode::Lossless {
            return Err("Automatic resizing is not supported in lossless mode".to_string());
        }
    }

    //validate color representation. 
    if let Some(color_type) = settings.color_type {
        if !capabilities.supported_color_types.contains(&color_type) {
            return Err("Requested color type is not supported for this format".to_string());
        }

        if settings.mode == ConversionMode::Lossless {
            return Err("Color conversion is not supported in lossless mode".to_string());
        }
    }
    
    //validate background settings
    let background = match settings.background_color.as_deref() {
        Some(color) => {
            if !capabilities.supports_background {
                return Err("Background replacement is not supported for this format".to_string());
            }

            if settings.mode == ConversionMode::Lossless {
                return Err("Background replacement is not supported in lossless mode".to_string());
            }

            let opaque_color = matches!(
                settings.color_type,
                Some(
                    ImageColorType::L8 |
                    ImageColorType::Rgb8 |
                    ImageColorType::L16 |
                    ImageColorType::Rgb16
                )
            );

            if !capabilities.background_on_auto_color && !opaque_color {
                return Err("Select a color representation without an alpha channel".to_string());
            }

            Some(parse_background_color(color)?)
        }
        None => None, 
    };

    // read and decode the original image
    report("Decoding original image...");

    let img = ImageReader::open(&settings.input_path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;

    //apply optional background replacement
    let img = match background {
        Some(color) => {
            if !img.color().has_alpha() {
                return Err("The original image has no alpha channel".to_string());
            }
            report("Blending image with background...");

            flatten_transparency(img, color)
        }

        None => img,
    };

    //apply optional image resizing
    let img = match &settings.resize {
        Some(resize_settings) => {
            report("Resizing image...");

            let resized = resize_image(img, resize_settings)?;

            report(&format!(
                "Image resized to {} x {}",
                resized.width(),
                resized.height()
            ));

            resized
        }
        None => img,
    };

    //apply optional color representation conversion
    let img = match settings.color_type {
        Some(color_type) => {
            report(&format!(
                "Converting color representation to {:?}...",
                color_type
            ));

            convert_color_type(img, color_type)
        }

        None => img,
    };

    //search for an encoded image within the target size
    let (target_bytes, output_width, output_height) = match settings.target_size_bytes {
        Some(target_size) => {

            report("Searching for suitable encoding quality...");

            let max_quality = settings.quality.unwrap_or(100);
            let speed = settings.speed.unwrap_or(4);
            let (bytes, width, height) = encode_with_auto_resize(
                &img, 
                target_format,
                target_size,
                max_quality,
                speed,
                settings.allow_auto_resize,
                report,
            )?;
            (Some(bytes), width, height)
        }

        None => {(None, img.width(), img.height())}
    };

    //create output file without overwritting original file
    report("Creating output file...");

    let output_file = File::options()
        .write(true)
        .create_new(true)
        .open(&settings.output_path)
        .map_err(|e| e.to_string())?;

    let mut writer = BufWriter::new(output_file);

    //Encode into the target format
    let result: Result<(), String> = if let Some(bytes) = target_bytes {

        report("Writing encoded image...");

        //image already encoded to target size
        writer.write_all(&bytes).map_err(|e| e.to_string())
    } else {

        report(&format!(
            "Encoding image to {}...", settings.target_format.to_uppercase()
        ));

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
                let encoder = match settings.compression {
                    Some(level) => {
                        let compression = match level {
                            CompressionLevel::Fast => CompressionType::Fast,
                            CompressionLevel::Standard => CompressionType::Default,
                            CompressionLevel::Best => CompressionType::Best,
                        };

                        PngEncoder::new_with_quality(
                            &mut writer,
                            compression,
                            FilterType::Adaptive,
                        )
                    }

                    None => PngEncoder::new(&mut writer),
                };

                if settings.color_type.is_some() {
                    encoder.write_image(
                        img.as_bytes(),
                        img.width(),
                        img.height(),
                        img.color().into(),
                    )
                    .map_err(|e| e.to_string())
                } else {
                    img.write_with_encoder(encoder)
                        .map_err(|e| e.to_string())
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

            report("Verifying lossless pixel preservation...");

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
    report("Finalizing conversion...");

    let output_size = fs::metadata(&settings.output_path)
        .map_err(|e| e.to_string())?
        .len();

    //Return conversion information
    Ok(ConversionResult {
        output_path: settings.output_path.clone(),
        output_size,
        output_format: settings.target_format.clone(),
        output_width,
        output_height,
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
            let mut encoder =
                JpegEncoder::new_with_quality(writer, quality);

            if let Some(gray) = img.as_luma8() {
                encoder.encode_image(gray)
                    .map_err(|e| e.to_string())
            } else {
                encoder.encode_image(&img.to_rgb8())
                    .map_err(|e| e.to_string())
            }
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
    report: &dyn Fn(&str),
) -> Result<Option<Vec<u8>>, String> {
    //trying the highest permitted quality 
    let mut buffer = Vec::new();

    report(&format!(
        "Testing quality {} at {} x {}...",
        max_quality,
        img.width(),
        img.height()
    )); 

    encode_with_quality(
        img, 
        &mut buffer, 
        format,
        max_quality,
        speed,
    )?;

    if buffer.len() as u64 <= target_size {
        return Ok(Some(buffer));
    }

    drop(buffer);

    //binary search (to find the closest possible options to the wanted quality)
    let mut low: u8 = 1; 
    let mut high: u8 = max_quality - 1;

    let mut best_result: Option<Vec<u8>> = None; 

    while low <= high {
        let quality = low + (high - low) / 2;
        let mut buffer = Vec::new();

        report(&format!(
            "Testing quality {} at {} x {}...",
            quality,
            img.width(),
            img.height()
        )); 

        encode_with_quality(
            img, 
            &mut buffer, 
            format,
            quality,
            speed,
        )?;

        let size = buffer.len() as u64;

        report(&format!(
            "Quality {}: {:.2} KB / {:.2} KB target",
            quality,
            size as f64 / 1000.0,
            target_size as f64 / 1000.0
        )); 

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
    Ok(best_result)
}

fn encode_with_auto_resize(
    img: &DynamicImage,
    format: ImageFormat,
    target_size: u64,
    max_quality: u8,
    speed: u8,
    allow_auto_resize: bool,
    report: &dyn Fn(&str),
) -> Result<(Vec<u8>, u32, u32), String> {
    //1st attempt: preserving the current resolution
    if let Some(buffer) = encode_to_target_size(
        img, 
        format, 
        target_size,
        max_quality,
        speed, 
        report,
    )? {
        return Ok((
            buffer,
            img.width(),
            img.height(),
        ));
    }

    //stop if user has not premitted resizing
    if !allow_auto_resize {
        return Err(format!("Could not achieve {} bytes using quality adjustment alone. Try enabling automatic resizing.", target_size));
    }

    let mut width = img.width();
    let mut height = img.height();

    //Limit number of resizing attemps
    for attempt in 1..=16 {
        //reduce dimensions by approx 20%
        let new_width = ((width as u64 * 4) / 5).max(1) as u32;
        let new_height = ((height as u64 * 4) / 5).max(1) as u32;

        //stop if further resizing is impossible
        if new_width == width && new_height == height {
            break;
        }

        width = new_width;
        height = new_height;

        println!(
            "Automatic resizing: {} x {}",
            width,
            height
        );

        report(&format!(
            "Automatic resizing (attempt {}/16): {} x {}...",
            attempt,
            width,
            height
        ));

        //always resize from starting img
        let resized = img.resize_exact(
            width, 
            height,
            ResizeFilterType::Lanczos3,
        );

        //search for a suitable quality at this resolution
        if let Some(buffer) = encode_to_target_size(
            &resized,
            format,
            target_size,
            max_quality,
            speed,
            report, 
        )? {
            return Ok((buffer, width, height));
        }
    }
    Err(format!("Could not achieve {} bytes within the automatic resizing limit", target_size))
}

fn calculate_resize_dimensions(
    img: &DynamicImage,
    settings: &ResizeSettings, 
) -> Result<(u32, u32), String> {
    let original_width = img.width() as f64;
    let original_height = img.height() as f64;

    if original_width == 0.0 || original_height == 0.0 {
        return Err("Invalid original image dimensions".to_string());
    }

    let (width, height) = match (
        settings.width,
        settings.height,
        settings.percent,
    ) {
        //percentage-based resizing
        (None, None, Some(percent)) => {
            if percent == 0 || percent > 400 {
                return Err("Resize percentage must be between 1 and 400".to_string());
            }

            let scale = percent as f64 / 100.0;

            (
                original_width * scale, 
                original_height * scale,
            )
            }

            //both width and height specified. 
            (Some(width), Some(height), None) => {
                if width == 0 || height == 0 {
                    return Err("Dimensions must be greater than zero".to_string());
                }

                if settings.keep_aspect_ratio {
                    let scale = (width as f64 / original_width)
                        .min(height as f64 / original_height);

                    (
                        original_width * scale,
                        original_height * scale,
                    )
                } else {
                    (width as f64, height as f64)
                }
            }

            //only width specified
            (Some(width), None, None)
                if settings.keep_aspect_ratio && width > 0 =>
            {
                let scale = width as f64 / original_width;

                (width as f64, original_height * scale)
            }

            //only height specified.
            (None, Some(height), None)
                if settings.keep_aspect_ratio && height > 0 => 
            {
                let scale = height as f64 / original_height;
                (original_width * scale, height as f64)
            }

            _ => {
                return Err("Invalid resize settings".to_string());
            }  
        };

        let width = width.round().max(1.0);
        let height = height.round().max(1.0);

        //prevent excessively large image allocations
        if width > 16383.0 || height > 16383.0 || width * height > 40_000_000.0
        {
            return Err("Requested image dimension are too large".to_string());
        }
        Ok((width as u32, height as u32))
    }


fn resize_image (
    img: DynamicImage, 
    settings: &ResizeSettings, 
 ) -> Result <DynamicImage, String> {
    let (width, height) = calculate_resize_dimensions(&img, settings)?;

    //avoid unnecessary resizing
    if width == img.width() && height == img.height() {
        return Ok(img);
    }

    let filter = match settings.filter.unwrap_or(ResizeFilter::Lanczos3) {
        ResizeFilter::Nearest => ResizeFilterType::Nearest,
        ResizeFilter::Triangle => ResizeFilterType::Triangle, 
        ResizeFilter::CatmullRom => ResizeFilterType::CatmullRom, 
        ResizeFilter::Gaussian => ResizeFilterType::Gaussian,
        ResizeFilter::Lanczos3 => ResizeFilterType::Lanczos3,
    };

    Ok(img.resize_exact(width,height,filter))
}

fn convert_color_type(
    img: DynamicImage,
    color_type: ImageColorType,
) -> DynamicImage {
    match color_type {
        ImageColorType::L8 => {
            DynamicImage::ImageLuma8(img.into_luma8())
        }
        ImageColorType::La8 => {
            DynamicImage::ImageLumaA8(img.into_luma_alpha8())
        }
         ImageColorType::Rgb8 => {
            DynamicImage::ImageRgb8(img.into_rgb8())
        }

        ImageColorType::Rgba8 => {
            DynamicImage::ImageRgba8(img.into_rgba8())
        }

        ImageColorType::L16 => {
            DynamicImage::ImageLuma16(img.into_luma16())
        }

        ImageColorType::La16 => {
            DynamicImage::ImageLumaA16(img.into_luma_alpha16())
        }

        ImageColorType::Rgb16 => {
            DynamicImage::ImageRgb16(img.into_rgb16())
        }

        ImageColorType::Rgba16 => {
            DynamicImage::ImageRgba16(img.into_rgba16())
        }
    }
}

fn parse_background_color(color: &str,) -> Result<[u16; 3], String> {
    let hex = color.strip_prefix('#').ok_or("Background color must begin with #")?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Background color must use #RRGGBB format".to_string());
    }
    let value = u32::from_str_radix(hex, 16).map_err(|_| "Invalid background color".to_string())?;
    
    let red = ((value >> 16) & 255) as u16;
    let green = ((value >> 8) & 255) as u16;
    let blue = (value & 255) as u16;

    Ok([
        red * 257,
        green * 257,
        blue * 257,
    ])
}

fn blend_channel(
    foreground: u16,
    background: u16,
    alpha: u16,
) -> u16 {
    let alpha = alpha as u64;
    let max = 65535_u64;

    let foreground = foreground as u64;
    let background = background as u64;

    let result = foreground * alpha + background * (max - alpha);

    ((result + max / 2) / max) as u16
}

fn flatten_transparency(
    img: DynamicImage, 
    background: [u16; 3],
) -> DynamicImage {
    let rgba = img.into_rgba16();

    let width = rgba.width();
    let height = rgba.height();

    let flattened = ImageBuffer::from_fn(
        width, 
        height,
        |x, y| {
            let pixel = rgba.get_pixel(x,y);

            let alpha = pixel[3];

            Rgb([
                blend_channel(
                    pixel[0],
                    background[0],
                    alpha,
                ),

                blend_channel(
                    pixel[1],
                    background[1],
                    alpha,
                ),

                blend_channel(
                    pixel[2],
                    background[2],
                    alpha,
                ),
            ])
        },
    );

    DynamicImage::ImageRgb16(flattened)
}