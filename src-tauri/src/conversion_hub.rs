//Determine what the file(s) can be converted into. 

use crate::converters;

pub fn supported_conversions(data: &[u8]) -> Vec<&'static str> {
    let mut options = Vec::new();

    options.extend(
        converters::image::supported_conversions(data)
    );

    options.sort_unstable();
    options.dedup();

    options
}