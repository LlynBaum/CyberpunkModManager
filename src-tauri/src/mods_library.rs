use std::fs::{read_dir};
use std::path::{PathBuf};
use serde::{Deserialize, Serialize};
use crate::app_config::AppConfig;
use crate::deploy;
use crate::staging::{clear_staged_mod, get_mod_paths, remove_staged_mod};
use crate::deploy::{deploy_mod};
use crate::extractors::ModFileType;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LibraryItem {
    Folder(Folder),
    Mod(Mod),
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

#[tauri::command]
pub fn get_root_folder(app_config: AppConfig) -> Folder {
    Folder {
        name: "root".to_string(),
        path: app_config.base_path.clone(),
    }
}

#[tauri::command]
pub async fn get_items(folder: Folder) -> Result<Vec<LibraryItem>, String> {
    let dir = read_dir(folder.path).map_err(|e| e.to_string())?;

    let mut items: Vec<LibraryItem> = vec![];

    for item in dir {
        let item = item.map_err(|e| e.to_string())?;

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

    Ok(items)
}

#[tauri::command]
pub async fn import_mod_archive(folder: Folder, archive: PathBuf) -> Result<(), String> {
    if !archive.is_file() {
        return Err("Tried to import something else then a fil.".to_string())
    }

    let file_name = archive.file_name().unwrap();
    let dest = folder.path.join(&file_name);

    if archive == dest {
        return Ok(());
    }

    if std::fs::rename(&archive, &dest).is_err() {
        std::fs::copy(&archive, &dest).map_err(|e| e.to_string())?;
        std::fs::remove_file(&archive).map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn move_mod(mod_file: Mod, target_folder: Folder) -> Result<(), String> {
    let dest = target_folder.path.join(&mod_file.path.file_name().unwrap());

    if mod_file.path == dest {
        return Ok(());
    }

    if std::fs::rename(&mod_file.path, &dest).is_err() {
        std::fs::copy(&mod_file.path, &dest).map_err(|e| e.to_string())?;
        std::fs::remove_file(&mod_file.path).map_err(|e| e.to_string())?;
    }

    Ok(())
}

// TODO: rename_mod_archive, delete_mod_archive, create_folder, move_folder, delete_folder, rename_folder
// TODO: working with mod files, you need also to update the mods in collections. Maybe not such a good idea. Maybe better if Collection only stores Mod names.

#[tauri::command]
pub async fn install_mod(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    let files = get_mod_paths(&app_config.base_path, &mod_file)?;
    deploy_mod(&app_config, &mod_file, &files)
}

#[tauri::command]
pub async fn uninstall_mod(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    deploy::uninstall_mod(&app_config, &mod_file)?;
    remove_staged_mod(&app_config.base_path, &mod_file.name)?;
    Ok(())
}

#[tauri::command]
pub async fn clear_all_mods(app_config: AppConfig) -> Result<(), String> {
    deploy::clear_all_mods(&app_config)?;
    clear_staged_mod(&app_config.base_path)?;
    Ok(())
}

// TODO: compact mod, choose a folder and put all zips from this folder into one big zip.

fn get_file_type(extension: &str) -> ModFileType {
    match extension {
        "zip" =>  ModFileType::Zip,
        "rar" =>  ModFileType::Rar,
        _ => ModFileType::Unknown(extension.to_string())
    }
}