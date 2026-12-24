use ::image::ImageFormat;

pub fn supported_conversions(data: &[u8]) -> Vec<&'static str> {
    if let Ok(file_format) = ::image::guess_format(data) {
        if file_format.reading_enabled() {
            return ImageFormat::all()
                .filter(|format| format.writing_enabled())
                .filter_map(|format| {
                    format.extensions_str().first().copied()
                })
                .collect();
        }
    }

    vec![]
}