use crate::models::FinanceData;
use std::fs;

const FILE_PATH: &str = "data/finances.json";

pub fn load() -> FinanceData {
    fs::read_to_string(FILE_PATH)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

pub fn save(data: &FinanceData) -> Result<(), String> {
    fs::create_dir_all("data").map_err(|e| e.to_string())?;

    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;

    fs::write(FILE_PATH, json).map_err(|e| e.to_string())
}
