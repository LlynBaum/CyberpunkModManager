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

fn save_deploy_file(deploy_path: &PathBuf, deployed_map: &HashMap<String, Vec<PathBuf>>) -> Result<(), String> {
    let json_file = get_deploy_file_path(deploy_path);
    create_dir_all(deploy_path).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(deployed_map).map_err(|e| e.to_string())?;
    std::fs::write(&json_file, json).map_err(|e| e.to_string())
}

fn load_deploy_file(deploy_path: &PathBuf) -> Result<HashMap<String, Vec<PathBuf>>, String> {
    let json_file = get_deploy_file_path(deploy_path);
    if !json_file.exists() {
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&json_file).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn get_deploy_file_path(base_path: &PathBuf) -> PathBuf {
    base_path.join("deployed_mods.json")
}

fn resolve_game_path(app_config: &AppConfig, file: &PathBuf) -> PathBuf {
    app_config.game_path.join(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extractors::ModFileType;
    use crate::test_utils::{clone_config, make_mod, setup_test_env};

    fn stage_fake_files(config: &AppConfig, mod_name: &str, files: &[(&str, &str)]) -> Vec<PathBuf> {
        let mod_stage_dir = get_staging_dir(&config.base_path).join(mod_name);
        let mut rel_paths = Vec::new();
        for (rel, content) in files {
            let full = mod_stage_dir.join(rel);
            if let Some(parent) = full.parent() {
                create_dir_all(parent).unwrap();
            }
            std::fs::write(&full, content).unwrap();
            rel_paths.push(PathBuf::from(rel));
        }
        rel_paths
    }

    #[test]
    fn load_deploy_file_returns_empty_map_when_missing() {
        let (_tmp, config) = setup_test_env();
        let staging_dir = get_staging_dir(&config.base_path);

        let result = load_deploy_file(&staging_dir).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn deploy_mod_creates_hard_links_and_writes_deploy_json() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let files = stage_fake_files(
            &config,
            "ModA",
            &[
                ("r6/scripts/mod_a.reds", "script content"),
                ("archive/pc/mod/mod_a.archive", "archive data"),
            ],
        );

        deploy_mod(&config, &mod_a, &files).unwrap();

        let staging_dir = get_staging_dir(&config.base_path);
        for rel in &files {
            let staged_file = staging_dir.join("ModA").join(rel);
            let game_file = config.game_path.join(rel);
            assert!(game_file.exists(), "expected deployed file {:?}", game_file);
            assert_eq!(
                std::fs::read_to_string(&game_file).unwrap(),
                std::fs::read_to_string(&staged_file).unwrap()
            );

            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let staged_ino = std::fs::metadata(&staged_file).unwrap().ino();
                let game_ino = std::fs::metadata(&game_file).unwrap().ino();
                assert_eq!(
                    staged_ino, game_ino,
                    "expected hard link (matching inode) for {:?}",
                    rel
                );
            }
        }

        let deploy_map = load_deploy_file(&staging_dir).unwrap();
        assert_eq!(deploy_map.get("ModA"), Some(&files));
    }

    #[test]
    fn deploy_mod_multiple_times_for_same_mod_succeeds() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let files = stage_fake_files(&config, "ModA", &[("r6/scripts/a.reds", "v1 content")]);

        deploy_mod(&config, &mod_a, &files).unwrap();
        deploy_mod(&config, &mod_a, &files).unwrap();

        let game_file = config.game_path.join("r6/scripts/a.reds");
        let staged_file = get_staging_dir(&config.base_path).join("ModA/r6/scripts/a.reds");
        assert_eq!(std::fs::read_to_string(&game_file).unwrap(), "v1 content");
        assert_eq!(std::fs::read_to_string(&staged_file).unwrap(), "v1 content");

        let deploy_map = load_deploy_file(&get_staging_dir(&config.base_path)).unwrap();
        assert_eq!(deploy_map.len(), 1);
        assert_eq!(deploy_map.get("ModA"), Some(&files));
    }

    #[test]
    fn get_deployed_mods_returns_all_mod_names_in_deploy_json() {
        let (_tmp, config) = setup_test_env();
        assert!(get_deployed_mods(clone_config(&config)).unwrap().is_empty());

        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);
        let files_a = stage_fake_files(&config, "ModA", &[("r6/scripts/a.reds", "a")]);
        let files_b = stage_fake_files(&config, "ModB", &[("r6/scripts/b.reds", "b")]);

        deploy_mod(&config, &mod_a, &files_a).unwrap();
        deploy_mod(&config, &mod_b, &files_b).unwrap();

        let mut names = get_deployed_mods(clone_config(&config)).unwrap();
        names.sort();
        assert_eq!(names, vec!["ModA".to_string(), "ModB".to_string()]);
    }

    #[test]
    fn is_mod_deployed_and_check_is_deployed_reflect_deploy_state() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);
        let files_a = stage_fake_files(&config, "ModA", &[("r6/scripts/a.reds", "a")]);

        assert!(!is_mod_deployed(&config, &mod_a).unwrap());
        assert!(check_is_deployed(&config, &mod_a).is_ok());

        deploy_mod(&config, &mod_a, &files_a).unwrap();

        assert!(is_mod_deployed(&config, &mod_a).unwrap());
        assert!(check_is_deployed(&config, &mod_a).is_err());

        assert!(!is_mod_deployed(&config, &mod_b).unwrap());
        assert!(check_is_deployed(&config, &mod_b).is_ok());
    }

    #[test]
    fn uninstall_mod_deletes_only_chosen_mod_files_and_updates_deploy_json() {
        let (_tmp, config) = setup_test_env();

        let vanilla_file = config.game_path.join("bin/x64/Cyberpunk2077.exe");
        create_dir_all(vanilla_file.parent().unwrap()).unwrap();
        std::fs::write(&vanilla_file, "vanilla").unwrap();

        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);
        let files_a = stage_fake_files(
            &config,
            "ModA",
            &[("r6/scripts/a1.reds", "a1"), ("r6/scripts/a2.reds", "a2")],
        );
        let files_b = stage_fake_files(&config, "ModB", &[("r6/scripts/b1.reds", "b1")]);

        deploy_mod(&config, &mod_a, &files_a).unwrap();
        deploy_mod(&config, &mod_b, &files_b).unwrap();

        uninstall_mod(&config, &mod_a).unwrap();

        assert!(!config.game_path.join("r6/scripts/a1.reds").exists());
        assert!(!config.game_path.join("r6/scripts/a2.reds").exists());
        assert!(config.game_path.join("r6/scripts/b1.reds").exists());
        assert!(vanilla_file.exists());

        let deploy_map = load_deploy_file(&get_staging_dir(&config.base_path)).unwrap();
        assert!(!deploy_map.contains_key("ModA"));
        assert_eq!(deploy_map.get("ModB"), Some(&files_b));

        // Uninstalling a mod that is not deployed should remain a no-op Ok
        assert!(uninstall_mod(&config, &mod_a).is_ok());
    }

    #[test]
    fn clear_all_mods_removes_all_mod_files_and_empties_deploy_json() {
        let (_tmp, config) = setup_test_env();

        let vanilla_file = config.game_path.join("r6/scripts/vanilla_core.reds");
        create_dir_all(vanilla_file.parent().unwrap()).unwrap();
        std::fs::write(&vanilla_file, "do not delete").unwrap();

        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);
        let files_a = stage_fake_files(&config, "ModA", &[("r6/scripts/a.reds", "a")]);
        let files_b = stage_fake_files(&config, "ModB", &[("archive/pc/mod/b.archive", "b")]);

        deploy_mod(&config, &mod_a, &files_a).unwrap();
        deploy_mod(&config, &mod_b, &files_b).unwrap();

        clear_all_mods(&config).unwrap();

        assert!(!config.game_path.join("r6/scripts/a.reds").exists());
        assert!(!config.game_path.join("archive/pc/mod/b.archive").exists());
        assert!(vanilla_file.exists());
        assert_eq!(std::fs::read_to_string(&vanilla_file).unwrap(), "do not delete");

        let deploy_map = load_deploy_file(&get_staging_dir(&config.base_path)).unwrap();
        assert!(deploy_map.is_empty());
    }
}