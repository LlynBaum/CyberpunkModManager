use std::path::{PathBuf};
use serde::{Deserialize, Serialize};
use regex::Regex;
use crate::app_config::AppConfig;
use crate::collections::{add_mod_to_collection, get_all_collection_of_mod, remove_from_all_collections, update_mod_name_in_collections};
use crate::{deploy, nexus};
use crate::staging::{clear_staged_mod, get_mod_paths, remove_staged_mod};
use crate::deploy::{check_is_deployed, deploy_mod, is_mod_deployed};
use crate::extractors::ModFileType;
use crate::extractors::ModFileType::Unknown;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LibraryItem {
    Folder(Folder),
    Mod(Mod),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Mod {
    pub name: String,
    pub path: PathBuf,
    pub file_type: ModFileType
}

#[derive(Clone, Serialize, Deserialize)]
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
    load_items_from_folder(&folder)
}

fn load_items_from_folder(folder: &Folder) -> Result<Vec<LibraryItem>, String> {
    let dir = std::fs::read_dir(&folder.path).map_err(|e| e.to_string())?;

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

            let file_type = get_file_type(&extension.to_str().unwrap());
            if let Unknown(_) = file_type {
                continue;
            }

            let name = path.file_stem().unwrap().to_str().unwrap();

            let m = Mod {
                name: name.to_string(),
                path: path.clone(),
                file_type
            };
            items.push(LibraryItem::Mod(m));
        }
    }

    Ok(items)
}

#[tauri::command]
pub async fn import_mod_archive(app_config: AppConfig, folder: Folder, archive: PathBuf) -> Result<(), String> {
    if !archive.is_file() {
        return Err("Tried to import something else then a fil.".to_string())
    }

    let file_name = archive.file_stem().unwrap().to_str().unwrap().to_string();
    let nexus_id = nexus::extract_nexus_id(&archive);
    nexus::set_nexus_mod_id_internal(&app_config, &file_name, &nexus_id)?;

    save_mod_archive(&folder.path, &archive)
}

fn save_mod_archive(folder: &PathBuf, archive: &PathBuf) -> Result<(), String> {
    let file_name = archive.file_name().unwrap();
    let dest = folder.join(&file_name);

    if archive == &dest {
        return Ok(());
    }

    rename_save(&archive, &dest)?;
    Ok(())
}

#[tauri::command]
pub async fn update_mod_archive(app_config: AppConfig, existing_mod: Mod, archive: PathBuf) -> Result<(), String> {
    if !archive.is_file() {
        return Err("Tried to import something else then a fil.".to_string())
    }

    let folder_path = existing_mod.path.parent();
    if folder_path.is_none() {
        return Err("Could not find target folder for mod file.".to_string())
    }

    let folder_path = folder_path.unwrap().to_path_buf();
    let file_name = archive.file_name().unwrap();
    let dest = folder_path.join(&file_name);

    if archive == existing_mod.path { return Ok(()); }
    if dest != existing_mod.path && dest.exists() {
        return Err("File already exists, rename the file you want to import.".to_string());
    }

    let is_deployed = is_mod_deployed(&app_config, &existing_mod)?;
    let collections = get_all_collection_of_mod(&app_config, &existing_mod)?;

    remove_from_all_collections(&app_config, &existing_mod)?;
    if is_deployed {
        uninstall_mod_internal(&app_config, &existing_mod)?;
    }

    std::fs::remove_file(&existing_mod.path).map_err(|e| e.to_string())?;
    save_mod_archive(&folder_path, &archive)?;

    let new_mod = Mod {
        name: dest.file_stem().unwrap().to_str().unwrap().to_string(),
        path: dest.clone(),
        file_type: get_file_type(dest.extension().unwrap().to_str().unwrap())
    };

    let renamed_mod = if new_mod.name == existing_mod.name {
        new_mod
    } else {
        rename_mod_archive_internal(&app_config, &new_mod, &existing_mod.name)?
    };

    if is_deployed {
        install_mod_internal(&app_config, &renamed_mod)?;
    }

    for collection in collections {
        add_mod_to_collection(&app_config, &collection, &renamed_mod)?;
    }

    Ok(())
}

#[tauri::command]
pub async fn move_mod(app_config: AppConfig, mod_file: Mod, target_folder: Folder) -> Result<(), String> {
    let dest = target_folder.path.join(&mod_file.path.file_name().unwrap());

    if mod_file.path == dest {
        return Ok(());
    }

    if dest.exists() {
        return Err("A file or folder with that name already exists.".to_string());
    }

    if std::fs::rename(&mod_file.path, &dest).is_err() {
        std::fs::copy(&mod_file.path, &dest).map_err(|e| e.to_string())?;
        std::fs::remove_file(&mod_file.path).map_err(|e| e.to_string())?;
    }

    let new_mod = Mod {
        name: mod_file.name.clone(),
        path: dest,
        file_type: mod_file.file_type.clone(),
    };
    update_mod_name_in_collections(&app_config, &mod_file, &new_mod)?;
    Ok(())
}

#[tauri::command]
pub async fn rename_mod_archive(app_config: AppConfig, mod_file: Mod, new_name: String) -> Result<(), String> {
    rename_mod_archive_internal(&app_config, &mod_file, &new_name)?;
    Ok(())
}

pub fn rename_mod_archive_internal(app_config: &AppConfig, mod_file: &Mod, new_name: &String) -> Result<Mod, String> {
    check_is_deployed(&app_config, &mod_file)?;
    let extension = match &mod_file.file_type {
        ModFileType::Zip => "zip".to_string(),
        ModFileType::Rar => "rar".to_string(),
        ModFileType::SevenZ => "7z".to_string(),
        ModFileType::Unknown(ext) => ext.clone()
    };

    let mut new_path = mod_file.path.clone();
    new_path.set_file_name(format!("{}.{}", new_name, extension));

    rename_save(&mod_file.path, &new_path)?;

    let new_mod = Mod {
        name: new_name.clone(),
        path: new_path,
        file_type: get_file_type(&extension),
    };
    update_mod_name_in_collections(&app_config, &mod_file, &new_mod)?;
    nexus::update_mod_name_in_nexus_map(&app_config, &mod_file.name, &new_mod.name)?;

    Ok(new_mod)
}

#[tauri::command]
pub async fn delete_mod_archive(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    check_is_deployed(&app_config, &mod_file)?;
    remove_from_all_collections(&app_config, &mod_file)?;
    std::fs::remove_file(&mod_file.path).map_err(|e| e.to_string())?;
    nexus::set_nexus_mod_id_internal(&app_config, &mod_file.name, &None)?; // None -> remove mod from list
    Ok(())
}

#[tauri::command]
pub async fn create_folder(folder: Folder, new_folder: String) -> Result<(), String> {
    let path = folder.path.join(new_folder);
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn delete_folder(app_config: AppConfig, folder: Folder) -> Result<(), String> {
    check_folder_not_deployed(&app_config, &folder)?;
    delete_all_mods_from_collections(&app_config, &folder)?;
    std::fs::remove_dir_all(&folder.path).map_err(|e| e.to_string())?;
    for_each_mod_in_folder(&folder, &mut |m| nexus::set_nexus_mod_id_internal(&app_config, &m.name, &None))?; // None -> remove mod from list
    Ok(())
}

#[tauri::command]
pub async fn rename_folder(app_config: AppConfig, folder: Folder, new_name: String) -> Result<(), String> {
    check_folder_not_deployed(&app_config, &folder)?;
    let old_folder = folder.clone();
    let mut new_path = folder.path.clone();
    new_path.set_file_name(new_name);
    std::fs::rename(&folder.path, &new_path).map_err(|e| e.to_string())?;
    update_collections_for_all_mods_in_folder(&app_config, &Folder {
        name: folder.name.clone(),
        path: new_path
    }, &old_folder)?;
    Ok(())
}

fn check_folder_not_deployed(app_config: &AppConfig, folder: &Folder) -> Result<(), String> {
    for_each_mod_in_folder(&folder, &mut |m| check_is_deployed(&app_config, &m))
}

fn update_collections_for_all_mods_in_folder(app_config: &AppConfig, folder: &Folder, old_folder: &Folder) -> Result<(), String> {
    for_each_mod_in_folder(&folder, &mut |m| {
        let relative = m.path.strip_prefix(&folder.path).map_err(|e| e.to_string())?;
        let old_mod_path = old_folder.path.join(relative);
        update_mod_name_in_collections(&app_config, &Mod {
            name: m.name.clone(),
            path: old_mod_path,
            file_type: m.file_type.clone()
        }, &m)
    })
}

fn delete_all_mods_from_collections(app_config: &AppConfig, folder: &Folder) -> Result<(), String> {
    for_each_mod_in_folder(&folder, &mut |m| remove_from_all_collections(&app_config, &m))
}

pub fn for_each_mod_in_folder<F>(folder: &Folder, action: &mut F) -> Result<(), String>
where
    F: FnMut(&Mod) -> Result<(), String>,
{
    let items = load_items_from_folder(folder)?;
    for item in items {
        match item {
            LibraryItem::Folder(sub) => for_each_mod_in_folder(&sub, action)?,
            LibraryItem::Mod(m) => action(&m)?,
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn install_mod(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    install_mod_internal(&app_config, &mod_file)
}

pub fn install_mod_internal(app_config: &AppConfig, mod_file: &Mod) -> Result<(), String> {
    let files = get_mod_paths(&app_config.base_path, &mod_file)?;
    deploy_mod(&app_config, &mod_file, &files)
}

#[tauri::command]
pub async fn uninstall_mod(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    uninstall_mod_internal(&app_config, &mod_file)
}

pub fn uninstall_mod_internal(app_config: &AppConfig, mod_file: &Mod) -> Result<(), String> {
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

fn get_file_type(extension: &str) -> ModFileType {
    match extension.to_ascii_lowercase().as_str() {
        "zip" =>  ModFileType::Zip,
        "rar" =>  ModFileType::Rar,
        "7c" =>  ModFileType::SevenZ,
        _ => ModFileType::Unknown(extension.to_string())
    }
}

fn rename_save(src: &PathBuf, dest: &PathBuf) -> Result<(), String> {
    if dest.exists() {
        return Err("A file or folder with that name already exists.".to_string());
    }

    if std::fs::rename(&src, &dest).is_err() {
        std::fs::copy(&src, &dest).map_err(|e| e.to_string())?;
        std::fs::remove_file(&src).map_err(|e| e.to_string())?;
    }

    Ok(())
}