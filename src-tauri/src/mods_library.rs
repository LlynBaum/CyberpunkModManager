use std::fs::{copy, create_dir_all, hard_link, read_dir};
use std::path::{PathBuf};
use serde::{Deserialize, Serialize};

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
    let staging_path = ensure_stating_folder_exists(&app_config)?;

    let paths = check_stage_list(&staging_path, &mod_file);

    if let Some(paths) = check_stage_list(&staging_path, &mod_file) {
        add_mod_to_game(&app_config, &staging_path, &paths);
        return Ok(());
    }

    let files = unzip_mod(&app_config, &mod_file)?;
    add_to_stage_list(&staging_path, &mod_file, &files);
    add_mod_to_game(&app_config, &staging_path, &files);

    Ok(())
}

fn add_mod_to_game(app_config: &AppConfig, stating_path: &PathBuf, files: &Vec<PathBuf>) {
    for file in files {
        let stating_path = stating_path.join(file);
        let dest_path = app_config.game_path.join(file);
        if hard_link(&stating_path, &dest_path).is_err() {
            copy(&stating_path, &dest_path).expect("Could not add mod to game directory");
        }

        // TODO: add to deploy JSON
    }
}

fn unzip_mod(app_config: &AppConfig, mod_file: &Mod) -> Result<Vec<PathBuf>, String> {
    return Err("ka".to_string());
}

fn check_stage_list(stating_path: &PathBuf, mod_file: &Mod) -> Option<Vec<PathBuf>> {
    return None;
}

fn add_to_stage_list(stating_path: &PathBuf, mod_file: &Mod, files: &Vec<PathBuf>) {

}

fn ensure_stating_folder_exists(app_config: &AppConfig) -> Result<PathBuf, String> {
    let stating_path = app_config.base_path.join(".stating");
    if stating_path.exists() {
        return Ok(stating_path);
    }

    if create_dir_all(&stating_path).is_ok() {
        return Ok(stating_path);
    }

    Err("Couldn't create stating folder.".to_string())
}

fn get_file_type(extension: &str) -> ModFileType {
    match extension {
        "zip" =>  ModFileType::Zip,
        "rar" =>  ModFileType::Rar,
        _ => ModFileType::Unknown(extension.to_string())
    }
}