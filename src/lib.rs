use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

pub fn history_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("erator_history.txt")
}

pub fn add_to_history(original: &str, result: &str) -> std::io::Result<()> {
    let path = history_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{} -> {}", original, result)?;
    Ok(())
}

pub fn load_history() -> Vec<String> {
    let path = history_path();
    fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

pub fn clear_history() -> std::io::Result<()> {
    fs::remove_file(history_path())
}

pub fn erate(text: &str) -> String {
    format!("{}erator", text)
}
