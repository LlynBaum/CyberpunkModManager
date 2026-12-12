use std::collections::HashMap;
use std::fs::create_dir_all;
use std::path::PathBuf;
use crate::mods_library::Mod;

pub fn get_mod_paths(base_path: &PathBuf, mod_file: &Mod) -> Result<Vec<PathBuf>, String> {
    let stating_path = ensure_stating_folder_exists(base_path)?;
    if let Some(paths) = check_stage_list(&stating_path, &mod_file.name)? {
        return Ok(paths);
    }
    stage_mod(&stating_path, &mod_file)
}

pub fn remove_staged_mod(base_path: &PathBuf, mod_name: &String) -> Result<(), String> {
    let staging_path = get_staging_dir(base_path);

    let staging_map = load_stage_file(&staging_path)?;
    if let Some(files) = staging_map.get(mod_name) {
        for file in files {
            std::fs::remove_file(file).map_err(|e| e.to_string())?;
        }

        remove_from_stage_list(&staging_path, mod_name)?;
    }

    Ok(())
}

pub fn clear_staged_mod(base_path: &PathBuf) -> Result<(), String> {
    let staging_path = get_staging_dir(base_path);
    let staging_map = load_stage_file(&staging_path)?;

    for mod_names in staging_map.keys() {
        remove_staged_mod(base_path, mod_names)?;
    }

    Ok(())
}

pub fn get_staging_dir(base_path: &PathBuf) -> PathBuf {
    base_path.join(".stating")
}

fn stage_mod(stating_path: &PathBuf, mod_file: &Mod) -> Result<Vec<PathBuf>, String> {
    let mod_staging_path = stating_path.join(&mod_file.name);
    create_dir_all(&mod_staging_path).map_err(|e| e.to_string())?;

    let zip_file = std::fs::File::open(&mod_file.path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| e.to_string())?;

    let mut files: Vec<PathBuf> = vec![];
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }

        if let Some(path) = entry.enclosed_name() {
            let out_path = mod_staging_path.join(&path);

            if let Some(parent_dir) = out_path.parent() {
                create_dir_all(parent_dir).map_err(|e| e.to_string())?;
            }

            let mut out_file = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
            files.push(path);
        }
    }

    add_to_stage_list(stating_path, &mod_file.name, &files)?;
    Ok(files)
}

fn check_stage_list(stating_path: &PathBuf, mod_name: &String) -> Result<Option<Vec<PathBuf>>, String> {
    let staging_map = load_stage_file(&stating_path).map_err(|e| e.to_string())?;
    Ok(staging_map.get(mod_name).cloned())
}

fn add_to_stage_list(stating_path: &PathBuf, mod_name: &String, files: &Vec<PathBuf>) -> Result<(), String> {
    let mut staging_map = load_stage_file(&stating_path)?;
    staging_map.insert(mod_name.clone(), files.clone());

    let json_file = get_stage_file_path(stating_path);
    let json = serde_json::to_string_pretty(&staging_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn remove_from_stage_list(stating_path: &PathBuf, mod_name: &String) -> Result<(), String> {
    let mut staging_map = load_stage_file(&stating_path)?;
    staging_map.remove(mod_name);

    let json_file = get_stage_file_path(stating_path);
    let json = serde_json::to_string_pretty(&staging_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())?;

    Ok(())
}

fn load_stage_file(stating_path: &PathBuf) -> Result<HashMap<String, Vec<PathBuf>>, String> {
    let json_file = get_stage_file_path(stating_path);
    if !json_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn ensure_stating_folder_exists(base_path: &PathBuf) -> Result<PathBuf, String> {
    let stating_path = get_staging_dir(base_path);
    if stating_path.exists() {
        return Ok(stating_path);
    }

    if create_dir_all(&stating_path).is_ok() {
        return Ok(stating_path);
    }

    Err("Couldn't create stating folder.".to_string())
}

fn get_stage_file_path(stating_path: &PathBuf) -> PathBuf {
    stating_path.join("staged_mods.json")
}