use anyhow::Result;
use rayon::prelude::*;
use serde_json::Value;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn collect_json_files(inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for input in inputs {
        if input.is_file() {
            if let Some(ext) = input.extension() {
                if ext == "json" {
                    files.push(input.clone());
                }
            }
        } else if input.is_dir() {
            for entry in WalkDir::new(input)
                .follow_links(true)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if entry.file_type().is_file() {
                    let path = entry.path();
                    if let Some(ext) = path.extension() {
                        if ext == "json" {
                            files.push(path.to_path_buf());
                        }
                    }
                }
            }
        }
    }
    Ok(files)
}

pub fn read_all(files: Vec<PathBuf>) -> Result<Vec<(PathBuf, Value)>> {
    let results: Vec<_> = files
        .par_iter()
        .filter_map(|path| {
            match std::fs::read_to_string(path) {
                Ok(content) => {
                    if content.trim().is_empty() {
                        eprintln!("🐣 Found an empty JSON file. I'm calling it 'egg.json'. Skipping. ({path})", path = path.display());
                        return None;
                    }
                    match serde_json::from_str::<Value>(&content) {
                        Ok(value) => Some(Ok((path.clone(), value))),
                        Err(e) => {
                            eprintln!("Skipping invalid JSON in {}: {}", path.display(), e);
                            None
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Skipping unreadable file {}: {}", path.display(), e);
                    None
                }
            }
        })
        .collect();

    let parsed: Result<Vec<_>> = results.into_iter().collect();
    parsed
}
