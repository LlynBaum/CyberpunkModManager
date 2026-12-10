use std::fs::{copy, create_dir_all, hard_link, read_dir};
use std::path::{PathBuf};
use serde::{Deserialize, Serialize};
use tauri::Error;
use crate::staging::{get_mod_paths, get_stating_dir};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LibraryItem {
    Folder(Folder),
    Mod(Mod),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ModFileType {
    Zip,
    Rar,
    Unknown(String),
}

#[derive(Serialize, Deserialize)]
pub struct Mod {
    pub name: String,
    pub path: PathBuf,
    pub file_type: ModFileType
}

#[derive(Serialize, Deserialize)]
pub struct Folder {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct AppConfig {
    pub game_path: PathBuf,
    pub base_path: PathBuf,
}

#[tauri::command]
pub fn get_root_folder(app_config: AppConfig) -> Folder {
    Folder {
        name: "root".to_string(),
        path: app_config.base_path.clone(),
    }
}

#[tauri::command]
pub fn get_items(folder: Folder) -> Vec<LibraryItem> {
    let dir = read_dir(folder.path).unwrap();
    let mut items: Vec<LibraryItem> = vec![];

    for item in dir {
        let item = item.unwrap();

        // skip hidden folders and stating folder
        if item.file_name().to_string_lossy().starts_with(".") {
            continue;
        }

        if item.metadata().unwrap().is_dir() {
            let dir_name = item.file_name();
            let name = dir_name.to_str().unwrap();
            let path = item.path();

            let folder = Folder {
                name: name.to_string(),
                path: path.clone()
            };
            items.push(LibraryItem::Folder(folder));
        } else if item.metadata().unwrap().is_file() {
            let path = item.path();
            if path.extension().is_none() {
                continue;
            }

            let Some(extension) = path.extension() else {
                continue;
            };

            if extension != "zip" && extension != "rar" {
                continue;
            }

            let name = path.file_stem().unwrap().to_str().unwrap();

            let m = Mod {
                name: name.to_string(),
                path: path.clone(),
                file_type: get_file_type(&extension.to_str().unwrap())
            };
            items.push(LibraryItem::Mod(m));
        }
    }

    items
}

#[tauri::command]
pub fn install_mod(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    let files = get_mod_paths(&app_config.base_path, &mod_file)?;
    deploy_mod(&app_config, &get_stating_dir(&app_config.base_path), &mod_file, &files)
}

fn deploy_mod(app_config: &AppConfig, stating_path: &PathBuf, mod_file: &Mod, files: &Vec<PathBuf>) -> Result<(), String> {
    for file in files {
        let src_path = stating_path.join(&mod_file.name).join(file);
        let dest_path = app_config.game_path.join(file);

        if let Some(path) = dest_path.parent() {
            create_dir_all(path).map_err(|e| e.to_string())?;
        }

        if dest_path.exists() {
            std::fs::remove_file(&dest_path).map_err(|e| e.to_string())?;
        }

        if hard_link(&src_path, &dest_path).is_err() {
            copy(&src_path, &dest_path).map_err(|e| e.to_string())?;
        }

        // TODO: add to deploy JSON
    }

    return Ok(());
}

fn get_file_type(extension: &str) -> ModFileType {
    match extension {
        "zip" =>  ModFileType::Zip,
        "rar" =>  ModFileType::Rar,
        _ => ModFileType::Unknown(extension.to_string())
    }
}