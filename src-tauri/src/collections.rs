use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::app_config::AppConfig;
use crate::mods_library::{for_each_mod_in_folder, Folder, Mod};

#[derive(Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    pub mods: Vec<Mod>,
}

#[tauri::command]
pub async fn create_collection(app_config: AppConfig, collection_name: String) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    if collections.contains_key(&collection_name) {
        return Err("Collection already exists".to_string());
    }

    collections.insert(collection_name.clone(), vec![]);
    write_collection(&collection_file, &collections)
}

#[tauri::command]
pub async fn rename_collection(app_config: AppConfig, collection_name: String, new_name: String) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    if collections.contains_key(&new_name) {
        return Err("Name already taken".into());
    }

    if let Some(collection) = collections.remove(&collection_name) {
        collections.insert(new_name, collection);
    } else {
        return Err("Collection does not exist".to_string());
    }

    write_collection(&collection_file, &collections)
}

#[tauri::command]
pub async fn delete_collection(app_config: AppConfig, collection_name: String) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;
    collections.remove(&collection_name);
    write_collection(&collection_file, &collections)
}

#[tauri::command]
pub async fn list_collections(app_config: AppConfig) -> Result<Vec<String>, String> {
    get_all_collection_names(&app_config)
}

#[tauri::command]
pub async fn get_collection(app_config: AppConfig, collection_name: String) -> Result<Collection, String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let collections = load_collections(&collection_file)?;
    if let Some(collection) = collections.get(&collection_name) {
        return Ok(Collection {
            name: collection_name,
            mods: collection.clone()
        });
    }

    Ok(Collection {
        name: collection_name,
        mods: vec![]
    })
}

#[tauri::command]
pub async fn list_all_collection_of_mod(app_config: AppConfig, mod_file: Mod) -> Result<Vec<String>, String> {
    get_all_collection_of_mod(&app_config, &mod_file)
}

pub fn get_all_collection_of_mod(app_config: &AppConfig, mod_file: &Mod) -> Result<Vec<String>, String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let collections = load_collections(&collection_file)?;

    let mut result: Vec<String> = vec![];
    for (name, mods) in collections {
        if mods.iter().any(|m| m.name == mod_file.name) {
            result.push(name);
        }
    }

    Ok(result)
}

#[tauri::command]
pub async fn add_to_collection(app_config: AppConfig, collection_name: String, mod_file: Mod) -> Result<(), String> {
    add_mod_to_collection(&app_config, &collection_name, &mod_file)
}

pub fn add_mod_to_collection(app_config: &AppConfig, collection_name: &String, mod_file: &Mod) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    if let Some(collection) = collections.get_mut(collection_name) {
        if collection.iter().any(|m| m.name == mod_file.name) {
            return Ok(());
        }

        collection.push(mod_file.clone());
        write_collection(&collection_file, &collections)?;
    }

    Ok(())
}

#[tauri::command]
pub async fn add_folder_to_collection(app_config: AppConfig, collection_name: String, folder: Folder) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    if let Some(collection) = collections.get_mut(&collection_name) {
        for_each_mod_in_folder(&folder, &mut |mod_file| {
            if collection.iter().any(|m| m.name == mod_file.name) {
                return Ok(());
            }

            collection.push(mod_file.clone());
            Ok(())
        })?;

        write_collection(&collection_file, &collections)?;
    }

    Ok(())
}

#[tauri::command]
pub async fn remove_from_collection(app_config: AppConfig, collection_name: String, mod_file: Mod) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    if let Some(collection) = collections.get_mut(&collection_name) {
        collection.retain(|m| m.name != mod_file.name);
        write_collection(&collection_file, &collections)?;
    }

    Ok(())
}

pub fn update_mod_name_in_collections(app_config: &AppConfig, old_mod: &Mod, new_mod: &Mod) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    for mod_list in collections.values_mut() {
        for m in mod_list.iter_mut() {
            if m.path == old_mod.path {
                *m = new_mod.clone(); // `*m` overwrites the Mod in-place!
            }
        }
    }
    
    write_collection(&collection_file, &collections)?;
    Ok(())
}

pub fn remove_from_all_collections(app_config: &AppConfig, mod_file: &Mod) -> Result<(), String> {
    let collection_file = get_collection_file(&app_config.base_path);
    let mut collections = load_collections(&collection_file)?;

    for collection in collections.values_mut() {
        collection.retain(|m| m.name != mod_file.name);
    }

    write_collection(&collection_file, &collections)?;
    Ok(())
}

fn get_all_collection_names(app_config: &AppConfig) -> Result<Vec<String>, String> {
    let path = get_collection_file(&app_config.base_path);

    if !path.exists() {
        return Ok(vec![]);
    }

    let collections = load_collections(&path)?;
    Ok(collections.keys().cloned().collect::<Vec<String>>())
}

fn write_collection(collection_file: &PathBuf, data: &HashMap<String, Vec<Mod>>) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    std::fs::write(&collection_file, json).map_err(|e| e.to_string())
}

fn load_collections(collection_file: &PathBuf) -> Result<HashMap<String, Vec<Mod>>, String> {
    if !collection_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&collection_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn get_collection_file(base_path: &PathBuf) -> PathBuf {
    base_path.join(".collections.json")
}