use std::collections::HashMap;
use std::fs::{copy, create_dir_all, hard_link};
use std::path::PathBuf;
use crate::app_config::AppConfig;
use crate::mods_library::{Mod};
use crate::staging::get_staging_dir;

#[tauri::command]
pub fn get_deployed_mods(app_config: AppConfig) -> Result<Vec<String>, String> {
    let stating_path = get_staging_dir(&app_config.base_path);
    let deployed_map = load_deploy_file(&stating_path)?;
    Ok(deployed_map.keys().cloned().collect::<Vec<String>>())
}

pub fn uninstall_mod(app_config: &AppConfig, mod_file: &Mod) -> Result<(), String> {
    let stating_path = get_staging_dir(&app_config.base_path);
    let mut deployed_map = load_deploy_file(&stating_path)?;

    if let Some(files) = deployed_map.remove(&mod_file.name) {
        delete_all_files(&app_config, &files)?;
    }

    save_deploy_file(&stating_path, &deployed_map)?;
    Ok(())
}

pub fn clear_all_mods(app_config: &AppConfig) -> Result<(), String> {
    let stating_path = get_staging_dir(&app_config.base_path);
    let deployed_map = load_deploy_file(&stating_path)?;

    for files in deployed_map.values() {
        delete_all_files(&app_config, files)?;
    }

    save_deploy_file(&stating_path, &HashMap::new())?;
    Ok(())
}

pub fn is_mod_deployed(app_config: &AppConfig, mod_file: &Mod) -> Result<bool, String> {
    let stating_path = get_staging_dir(&app_config.base_path);
    let deployed_map = load_deploy_file(&stating_path)?;
    if deployed_map.contains_key(&mod_file.name) {
        return Ok(true);
    }

    Ok(false)
}

pub fn check_is_deployed(app_config: &AppConfig, mod_file: &Mod) -> Result<(), String> {
    if is_mod_deployed(app_config, mod_file)? {
        return Err("Mod is still installed.".to_string());
    }
    
    Ok(())
}

fn delete_all_files(app_config: &AppConfig, files: &Vec<PathBuf>) -> Result<(), String> {
    for file in files {
        let dest_path = &resolve_game_path(&app_config, &file);
        if !dest_path.exists(){
            continue;
        }
        std::fs::remove_file(dest_path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn deploy_mod(app_config: &AppConfig, mod_file: &Mod, files: &Vec<PathBuf>) -> Result<(), String> {
    let stating_path = get_staging_dir(&app_config.base_path);

    for file in files {
        let src_path = stating_path.join(&mod_file.name).join(file);
        let dest_path = resolve_game_path(app_config, file);

        if let Some(path) = dest_path.parent() {
            create_dir_all(path).map_err(|e| e.to_string())?;
        }

        if dest_path.exists() {
            std::fs::remove_file(&dest_path).map_err(|e| e.to_string())?;
        }

        if hard_link(&src_path, &dest_path).is_err() {
            copy(&src_path, &dest_path).map_err(|e| e.to_string())?;
        }
    }

    add_to_deploy_list(&mod_file.name, &stating_path, &files)?;
    Ok(())
}

fn add_to_deploy_list(mod_name: &String, stating_path: &PathBuf, files: &Vec<PathBuf>) -> Result<(), String> {
    let mut deployed_map = load_deploy_file(&stating_path)?;
    deployed_map.insert(mod_name.clone(), files.clone());
    save_deploy_file(stating_path, &deployed_map)
}

fn save_deploy_file(stating_path: &PathBuf, deployed_map: &HashMap<String, Vec<PathBuf>>) -> Result<(), String> {
    let json_file = get_deploy_file_path(stating_path);
    create_dir_all(stating_path).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(deployed_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn load_deploy_file(stating_path: &PathBuf) -> Result<HashMap<String, Vec<PathBuf>>, String> {
    let json_file = get_deploy_file_path(stating_path);
    if !json_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn get_deploy_file_path(stating_path: &PathBuf) -> PathBuf {
    stating_path.join("deployed_mods.json")
}

fn resolve_game_path(app_config: &AppConfig, file: &PathBuf) -> PathBuf {
    app_config.game_path.join(file)
}