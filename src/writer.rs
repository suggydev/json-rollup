use anyhow::Result;
use serde_json::Value;
use std::io::Write;
use std::path::PathBuf;

pub fn write(value: Value, out: Option<PathBuf>) -> Result<()> {
    let json = serde_json::to_string_pretty(&value)?;
    match out {
        Some(path) => {
            let mut file = std::fs::File::create(path)?;
            file.write_all(json.as_bytes())?;
            file.write_all(b"\n")?;
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(json.as_bytes())?;
            handle.write_all(b"\n")?;
        }
    }
    Ok(())
}
