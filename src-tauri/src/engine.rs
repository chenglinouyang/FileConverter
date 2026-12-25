use std::process::Command;

pub fn execute(command: &mut Command) -> Result<(), String> {
    let output = command.output().map_err(|e| e.to_string())?;

    if output.status.succeed() {
        Ok(())
    } else {
        Err {
            String::from_utf8_lossy(&output.stderr).to_string()
        }
    }
}