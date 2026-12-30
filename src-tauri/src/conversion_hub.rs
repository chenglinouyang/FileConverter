//collects all the available conversino capabilities and route conversion requests to the appropriate converter.

use crate::converters;

use crate::models:: {
    ConversionOption, 
    ConversionSettings,
    ConversionResult,
};

pub fn supported_conversions(data: &[u8]) -> Vec<ConversionOption> {
    let mut options = Vec::new();

    options.extend(converters::image::supported_conversions(data));
    //options.extend(converters::video::supported_conversion(data));
    //so on so forth

    options.sort_unstable_by(|a,b| {
        a.target_format.cmp(b.target_format)
    });

    options
}

pub fn convert(
    settings: &ConversionSettings,
    report: &dyn Fn(&str),
) -> Result<ConversionResult, String> {
    converters::image::convert(settings, report)
}
