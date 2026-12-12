use std::fs::{create_dir_all, read_dir};
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::app_config::AppConfig;
use crate::mods_library::{Mod};

#[derive(Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    pub mods: Vec<Mod>,
}

#[tauri::command]
pub async fn create_collection(app_config: AppConfig, collection_name: String) -> Result<(), String> {
    let path = ensure_collection_folder_exists(&app_config.base_path)?;

    if get_collection_file_path(&path, &collection_name).exists() {
        return Err("Collection already exists".to_string());
    }

    let content: Vec<Mod> = vec![];

    let collection = Collection {
        name: collection_name,
        mods: content
    };

    write_collection(&path, &collection)
}

#[tauri::command]
pub async fn list_collections(app_config: AppConfig) -> Result<Vec<String>, String> {
    let path = get_collection_dir(&app_config.base_path);

    if !path.exists() {
        return Ok(vec![]);
    }

    let mut collection_names: Vec<String> = vec![];

    let dir = read_dir(path).map_err(|e| e.to_string())?;
    for item in dir {
        if item.is_err() {
            continue;
        }

        let item = item.unwrap();
        let path = item.path();
        if let Some(ext) = path.extension() {
            if ext.to_ascii_lowercase() != "json" {
                continue;
            }

            let name = path.file_stem().unwrap().to_str().unwrap();
            collection_names.push(name.to_string());
        }
    }

    Ok(collection_names)
}

#[tauri::command]
pub async fn get_collection(app_config: AppConfig, collection_name: String) -> Result<Collection, String> {
    let collection_dir = get_collection_dir(&app_config.base_path);
    load_collection(&collection_dir, &collection_name)
}

#[tauri::command]
pub async fn add_to_collection(app_config: AppConfig, collection_name: String, mod_file: Mod) -> Result<(), String> {
    let collection_dir = get_collection_dir(&app_config.base_path);
    let mut collection = load_collection(&collection_dir, &collection_name)?;

    if collection.mods.iter().any(|m| m.name == mod_file.name) {
        return Ok(());
    }

    collection.mods.push(mod_file);
    write_collection(&collection_dir, &collection)
}


#[tauri::command]
pub async fn remove_from_collection(app_config: AppConfig, collection_name: String, mod_file: Mod) -> Result<(), String> {
    let collection_dir = get_collection_dir(&app_config.base_path);
    let mut collection = load_collection(&collection_dir, &collection_name)?;

    collection.mods.retain(|m| m.name != mod_file.name);
    write_collection(&collection_dir, &collection)
}

fn write_collection(collection_dir: &PathBuf, collection: &Collection) -> Result<(), String> {
    let json_file = get_collection_file_path(collection_dir, &collection.name);
    let json = serde_json::to_string_pretty(&collection).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn load_collection(collection_dir: &PathBuf, collection_name: &String) -> Result<Collection, String> {
    let json_file = get_collection_file_path(collection_dir, collection_name);
    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn ensure_collection_folder_exists(base_path: &PathBuf) -> Result<PathBuf, String> {
    let collection_dir = get_collection_dir(base_path);
    if collection_dir.exists() {
        return Ok(collection_dir);
    }

    if create_dir_all(&collection_dir).is_ok() {
        return Ok(collection_dir);
    }

    Err("Couldn't create stating folder.".to_string())
}


fn get_collection_dir(base_path: &PathBuf) -> PathBuf {
    base_path.join(".collections")
}

fn get_collection_file_path(collection_dir: &PathBuf, collection: &String) -> PathBuf {
    collection_dir.join(format!("{}.json", collection))
}