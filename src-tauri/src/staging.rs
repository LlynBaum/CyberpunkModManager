use std::collections::HashMap;
use std::path::PathBuf;

pub fn check_stage_list(stating_path: &PathBuf, mod_name: &String) -> Result<Option<Vec<PathBuf>>, String> {
    let staging_map = load_stage_file(&stating_path).map_err(|e| e.to_string())?;
    Ok(staging_map.get(mod_name).cloned())
}

pub fn add_to_stage_list(stating_path: &PathBuf, mod_name: &String, files: &Vec<PathBuf>) -> Result<(), String> {
    let mut staging_map = load_stage_file(&stating_path)?;
    staging_map.insert(mod_name.clone(), files.clone());

    let json_file = stating_path.join("staged_mods.json");
    let json = serde_json::to_string_pretty(&staging_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn load_stage_file(stating_path: &PathBuf) -> Result<HashMap<String, Vec<PathBuf>>, String> {
    let json_file = stating_path.join("staged_mods.json");
    if !json_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}