use std::fs::create_dir_all;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize)]
pub struct AppConfig {
    pub game_path: PathBuf,
    pub base_path: PathBuf,
}

#[tauri::command]
pub async fn load_app_config(app: AppHandle) -> Result<AppConfig, String> {
    let config_dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    create_dir_all(&config_dir).map_err(|e| e.to_string())?;

    let json_file = get_config_file_path(&config_dir);

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_app_config(app: AppHandle, app_config: AppConfig) -> Result<(), String> {
    let config_dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    create_dir_all(&config_dir).map_err(|e| e.to_string())?;

    if !app_config.base_path.exists() {
        create_dir_all(&app_config.base_path).map_err(|e| e.to_string())?;
    }

    let json_file = get_config_file_path(&config_dir);

    let json = serde_json::to_string_pretty(&app_config).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn get_config_file_path(config_path: &PathBuf) -> PathBuf {
    config_path.join("config.json")
}