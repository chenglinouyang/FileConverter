use std::process::Command;
use std::path::Path;
use crate::engine;

pub fn convert(
    input: &Path, 
    output: &Path
) -> Results<(), String> {
    engine::execute(
        Command::new("ffmpeg")
            .arg("-n")
            .arg("-i")
            .arg(input)
            .arg(output)
    )
}
