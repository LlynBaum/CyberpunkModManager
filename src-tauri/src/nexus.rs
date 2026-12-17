use std::collections::HashMap;
use std::path::PathBuf;
use regex::Regex;
use crate::app_config::AppConfig;

// What is this about?
// Nexus included there Mod ID in the filename when you download the archive manually.
// We can take advantage of this by trying to extract that ID if a file gets imported and store it. Or the other option, let the user set it.
// We use that information to generate a link to the nexus mod page in the frontend.

// Standard Nexus manual download filename format: "<ModName>-<ModId>-<Version>-<UnixTimestamp>"
// Example: "redscript-1511-0-5-32-1729621740" -> capture group 1 = "1511"
static RE_STANDARD_FORMAT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"-(\d{1,7})-[\w.+-]+-\d{9,11}$").unwrap());

// ISO-timestamped Nexus archive filename format: "<ModName> <ModId> <Version> <YYYY-MM-DDTHH-MMZ> [Hash]"
// Example: "RED4ext 2380 1.31.0 2026-10-24T17-28Z zhqmhWWqS" -> capture group 1 = "2380"
static RE_ISO_FORMAT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"\s(\d{1,7})\s+\S+\s+\d{4}-\d{2}-\d{2}T\d{2}-\d{2}Z(?:\s+\S+)?$").unwrap());

#[tauri::command]
pub async fn get_nexus_mod_ids(app_config: AppConfig) -> Result<HashMap<String, String>, String> {
    let nexus_map = load_nexus_file(&app_config.base_path)?;
    Ok(nexus_map)
}

#[tauri::command]
pub async fn set_nexus_mod_id(app_config: AppConfig, mod_name: String, nexus_id: Option<String>) -> Result<(), String> {
    set_nexus_mod_id_internal(&app_config, &mod_name, &nexus_id)
}

pub fn set_nexus_mod_id_internal(app_config: &AppConfig, mod_name: &String, nexus_id: &Option<String>) -> Result<(), String> {
    let mut nexus_map = load_nexus_file(&app_config.base_path)?;

    if let Some(id) = nexus_id {
        nexus_map.insert(mod_name.clone(), id.clone());
    } else {
        nexus_map.remove(mod_name);
    }

    save_nexus_file(&app_config.base_path, &nexus_map)?;
    Ok(())
}

pub fn update_mod_name_in_nexus_map(app_config: &AppConfig, mod_name: &String, new_name: &String) -> Result<(), String> {
    let mut nexus_map = load_nexus_file(&app_config.base_path)?;

    if let Some(id) = nexus_map.remove(mod_name) {
        nexus_map.insert(new_name.clone(), id);
        save_nexus_file(&app_config.base_path, &nexus_map)?;
    }

    Ok(())
}

pub fn extract_nexus_id(archive: &PathBuf) -> Option<String> {
    let file_stem = archive.file_stem();
    if file_stem.is_none() {
        return None;
    }

    let file_stem = file_stem.unwrap();
    let file_stem_str = file_stem.to_str();
    if file_stem_str.is_none() {
        return None;
    }

    let file_stem_str = file_stem_str.unwrap();

    if let Some(caps) = RE_STANDARD_FORMAT.captures(file_stem_str) {
        let id = caps[1].to_string();
        return Some(id);
    }

    if let Some(caps) = RE_ISO_FORMAT.captures(file_stem_str) {
        let id = caps[1].to_string();
        return Some(id);
    }

    None
}

fn save_nexus_file(base_path: &PathBuf, deployed_map: &HashMap<String, String>) -> Result<(), String> {
    let json_file = get_nexus_map_file(base_path);
    let json = serde_json::to_string_pretty(deployed_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn load_nexus_file(base_path: &PathBuf) -> Result<HashMap<String, String>, String> {
    let json_file = get_nexus_map_file(base_path);
    if !json_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn get_nexus_map_file(base_path: &PathBuf) -> PathBuf {
    base_path.join(".nexus_map.json")
}

#[cfg(test)]
mod tests {
    use crate::test_utils;
    use super::*;

    #[test]
    fn extract_standard_nexus_id() {
        let path = PathBuf::from("/tmp/redscript-1511-0-5-32-1729621740.zip");
        assert_eq!(extract_nexus_id(&path), Some("1511".to_string()));
    }

    #[test]
    fn extract_iso_nexus_id() {
        let path = PathBuf::from("/tmp/RED4ext 2380 1.31.0 2026-10-24T17-28Z zhqmhWWqS.zip");
        assert_eq!(extract_nexus_id(&path), Some("2380".to_string()));
    }

    #[test]
    fn set_nexus_mod_id_add_id() {
        let (_temp, config) = test_utils::setup_test_env();

        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &Some("123".to_string()));
        assert_eq!(result, Ok(()));

        let file_io_result = load_nexus_file(&config.base_path);
        assert_eq!(file_io_result.is_ok(), true);

        let map = file_io_result.unwrap();
        assert_eq!(map.contains_key("test"), true);
        assert_eq!(map.get("test"), Some(&"123".to_string()));
    }

    #[test]
    fn set_nexus_mod_id_replace_existing() {
        let (_temp, config) = test_utils::setup_test_env();

        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &Some("123".to_string()));
        assert_eq!(result, Ok(()));
        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &Some("321".to_string()));
        assert_eq!(result, Ok(()));

        let file_io_result = load_nexus_file(&config.base_path);
        assert_eq!(file_io_result.is_ok(), true);

        let map = file_io_result.unwrap();
        assert_eq!(map.contains_key("test"), true);
        assert_eq!(map.get("test"), Some(&"321".to_string()));
    }

    #[test]
    fn set_nexus_mod_id_remove() {
        let (_temp, config) = test_utils::setup_test_env();

        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &Some("123".to_string()));
        assert_eq!(result, Ok(()));
        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &None);
        assert_eq!(result, Ok(()));

        let file_io_result = load_nexus_file(&config.base_path);
        assert_eq!(file_io_result.is_ok(), true);

        let map = file_io_result.unwrap();
        assert_eq!(map.contains_key("test"), false);
    }

    #[test]
    fn update_mod_name_in_nexus_map_does_nothing() {
        let (_temp, config) = test_utils::setup_test_env();

        let result = update_mod_name_in_nexus_map(&config, &"test".to_string(), &"renamed".to_string());
        assert_eq!(result, Ok(()));

        let file_io_result = load_nexus_file(&config.base_path);
        assert_eq!(file_io_result.is_ok(), true);

        let map = file_io_result.unwrap();
        assert_eq!(map.is_empty(), true);
    }

    #[test]
    fn update_mod_name_in_nexus_map_renames_key() {
        let (_temp, config) = test_utils::setup_test_env();

        let result = set_nexus_mod_id_internal(&config, &"test".to_string(), &Some("123".to_string()));
        assert_eq!(result, Ok(()));

        let result = update_mod_name_in_nexus_map(&config, &"test".to_string(), &"renamed".to_string());
        assert_eq!(result, Ok(()));

        let file_io_result = load_nexus_file(&config.base_path);
        assert_eq!(file_io_result.is_ok(), true);

        let map = file_io_result.unwrap();
        assert_eq!(map.contains_key("renamed"), true);
        assert_eq!(map.get("renamed"), Some(&"123".to_string()));
    }
}