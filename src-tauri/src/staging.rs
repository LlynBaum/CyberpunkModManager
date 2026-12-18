use std::collections::HashMap;
use std::fs::{create_dir_all, remove_dir_all, remove_file};
use std::path::PathBuf;
use crate::extractors::get_archive_provider;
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

    remove_dir_all(staging_path.join(mod_name)).map_err(|e| e.to_string())?;
    remove_from_stage_list(&staging_path, mod_name)?;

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

fn stage_mod(stating_path: &PathBuf, mod_file: &Mod) -> Result<Vec<PathBuf>, String> {
    let mod_staging_path = stating_path.join(&mod_file.name);
    create_dir_all(&mod_staging_path).map_err(|e| e.to_string())?;

    let provider = get_archive_provider(mod_file)?;
    let files = provider.extract(&mod_file.path, &mod_staging_path)?;

    let mut result: Vec<PathBuf> = vec![];

    for file in files {
        // At root of zip file
        if file.components().count() == 1 {
            // Mod authors sometimes include at the root of the zip file some README or similar things. We don't need them, so we ignore them
            let ignored_exts = ["txt", "md", "png", "jpg", "jpeg", "pdf", "url"];

            let ext = file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
            if ext.is_some() && ignored_exts.contains(&ext.unwrap().as_str()) {
                let path = mod_staging_path.join(&file);
                remove_file(&path).map_err(|e| e.to_string())?;
                continue;
            }
        }

        result.push(file);
    }

    if let Err(err) = validate_mod(&result) {
        remove_dir_all(&mod_staging_path).map_err(|e| e.to_string())?;
        return Err(err);
    }

    add_to_stage_list(stating_path, &mod_file.name, &result)?;
    Ok(result)
}

fn validate_mod(files: &Vec<PathBuf>) -> Result<(), String> {
    let valid_roots = ["archive", "r6", "bin", "red4ext", "mods", "engine"];

    if files.is_empty() {
        return Err("Mod does not contain any files that can be installed".to_string());
    }

    for file in files {
        if file.components().count() < 2 {
            return Err(format!("Invalid path '{}' — expected archive, r6, bin, red4ext, mods, or engine", file.display()));
        }

        if let Some(first) = file.components().next() {
            let top_folder = first.as_os_str().to_string_lossy().to_ascii_lowercase();
            if !valid_roots.contains(&top_folder.as_str()) {
                return Err(format!("Invalid path '{}' — expected archive, r6, bin, red4ext, mods, or engine", file.display()));
            }
        }
    }

    Ok(())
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

pub fn get_staging_dir(base_path: &PathBuf) -> PathBuf {
    base_path.join(".staging")
}

fn get_stage_file_path(staging_path: &PathBuf) -> PathBuf {
    staging_path.join("staged_mods.json")
}

#[cfg(test)]
mod tests {
    use crate::extractors::ModFileType;
    use crate::test_utils;
    use super::*;

    #[test]
    fn stage_mod_ignore_root_files() {
        for ext in ["txt", "md", "png", "jpg", "jpeg", "pdf", "url"] {
            let (_temp, config) = test_utils::setup_test_env();
            let mod_path = config.base_path.join("MyMod.zip");
            test_utils::create_test_zip(
                &mod_path,
                &[
                    ("archive/pc/mod/test.archive", "fake-mod-bytes"),
                    (&format!("README.{}", ext), "should be ignored")
                ]);

            let mod_file = Mod {
                name: "test".to_string(),
                path: mod_path,
                file_type: ModFileType::Zip
            };

            let result = stage_mod(&config.base_path, &mod_file);

            assert!(result.is_ok(), "failed for extension: {ext}");
            let file_paths = result.unwrap();
            assert_eq!(file_paths.iter().count(), 1);
        }
    }

    #[test]
    fn stage_mod_return_all_valid_files() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_path = config.base_path.join("MyMod.zip");
        test_utils::create_test_zip(
            &mod_path,
        &[
            ("archive/pc/mod/test.archive", "fake-mod-bytes"),
        ]);

        let mod_file = Mod {
            name: "test".to_string(),
            path: mod_path,
            file_type: ModFileType::Zip
        };

        let result = stage_mod(&config.base_path, &mod_file);
        assert!(result.is_ok());
        let file_paths = result.unwrap();
        assert_eq!(file_paths.iter().count(), 1);
        assert_eq!(file_paths[0].to_str().unwrap(), "archive/pc/mod/test.archive");
    }

    #[test]
    fn get_mod_paths_ignores_root_files_and_deletes_them_from_staging() {
        for ext in ["txt", "md", "png", "jpg", "jpeg", "pdf", "url", "TXT", "MD"] {
            let (_temp, config) = test_utils::setup_test_env();
            let mod_path = config.base_path.join("MyMod.zip");
            let root_name = format!("README.{ext}");
            test_utils::create_test_zip(
                &mod_path,
                &[
                    ("archive/pc/mod/test.archive", "mod-bytes"),
                    (&root_name, "ignore-me"),
                ],
            );

            let mod_file = test_utils::make_mod("MyMod", mod_path, ModFileType::Zip);
            let paths = get_mod_paths(&config.base_path, &mod_file)
                .unwrap_or_else(|e| panic!("failed for ext {ext}: {e}"));

            assert_eq!(paths, vec![PathBuf::from("archive/pc/mod/test.archive")]);
            assert!(!get_staging_dir(&config.base_path).join("MyMod").join(&root_name).exists());
        }
    }

    #[test]
    fn get_mod_paths_returns_all_relative_files_and_writes_staged_json() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_path = config.base_path.join("ComboMod.zip");
        test_utils::create_test_zip(
            &mod_path,
            &[
                ("archive/pc/mod/combo.archive", "archive-bytes"),
                ("r6/tweaks/combo.yaml", "yaml-bytes"),
                ("bin/x64/plugins/cyber_engine_tweaks/mods/combo/init.lua", "lua-bytes"),
            ],
        );

        let mod_file = test_utils::make_mod("ComboMod", mod_path, ModFileType::Zip);
        let paths = get_mod_paths(&config.base_path, &mod_file).unwrap();

        assert_eq!(paths.len(), 3);
        assert!(paths.contains(&PathBuf::from("archive/pc/mod/combo.archive")));
        assert!(paths.contains(&PathBuf::from("r6/tweaks/combo.yaml")));
        assert!(paths.contains(&PathBuf::from("bin/x64/plugins/cyber_engine_tweaks/mods/combo/init.lua")));

        let staging_dir = get_staging_dir(&config.base_path);
        let staged_map = load_stage_file(&staging_dir).unwrap();
        assert_eq!(staged_map.get("ComboMod"), Some(&paths));

        // Second call returns cached paths from staged_mods.json even if zip is removed
        remove_file(&mod_file.path).unwrap();
        let cached = get_mod_paths(&config.base_path, &mod_file).unwrap();
        assert_eq!(cached, paths);
    }

    #[test]
    fn get_mod_paths_accepts_all_valid_cyberpunk_root_folders() {
        for root in ["archive", "r6", "bin", "red4ext", "mods", "engine", "Archive", "R6"] {
            let (_temp, config) = test_utils::setup_test_env();
            let mod_path = config.base_path.join(format!("Mod_{root}.zip"));
            let rel = format!("{root}/sub/file.dat");
            test_utils::create_test_zip(&mod_path, &[(&rel, "data")]);

            let mod_file = test_utils::make_mod(&format!("Mod_{root}"), mod_path, ModFileType::Zip);
            let result = get_mod_paths(&config.base_path, &mod_file);
            assert!(result.is_ok(), "expected root folder '{root}' to be valid: {:?}", result);
            assert_eq!(result.unwrap(), vec![PathBuf::from(&rel)]);
        }
    }

    #[test]
    fn get_mod_paths_errors_on_invalid_structure_and_cleans_up_staging() {
        let invalid_cases: &[(&str, &[(&str, &str)])] = &[
            ("unknown_top_folder", &[("MyModWrapper/archive/pc/mod/a.archive", "data")]),
            ("loose_non_ignored_root_file", &[("loose.archive", "data")]),
            ("only_ignored_readme", &[("README.txt", "only docs")]),
        ];

        for (case_name, entries) in invalid_cases {
            let (_temp, config) = test_utils::setup_test_env();
            let mod_path = config.base_path.join("BadMod.zip");
            test_utils::create_test_zip(&mod_path, entries);

            let mod_file = test_utils::make_mod("BadMod", mod_path, ModFileType::Zip);
            let result = get_mod_paths(&config.base_path, &mod_file);
            assert!(result.is_err(), "expected error for case '{case_name}'");

            let staging_dir = get_staging_dir(&config.base_path);
            assert!(!staging_dir.join("BadMod").exists(), "staging folder should be cleaned up for '{case_name}'");
            let staged_map = load_stage_file(&staging_dir).unwrap();
            assert!(!staged_map.contains_key("BadMod"), "staged_mods.json should not contain failed mod for '{case_name}'");
        }
    }

    #[test]
    fn remove_staged_mod_clears_only_chosen_mod_dir_and_json_entry() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_a_path = config.base_path.join("ModA.zip");
        let mod_b_path = config.base_path.join("ModB.zip");
        test_utils::create_test_zip(&mod_a_path, &[("archive/pc/mod/a.archive", "a")]);
        test_utils::create_test_zip(&mod_b_path, &[("r6/tweaks/b.yaml", "b")]);

        let mod_a = test_utils::make_mod("ModA", mod_a_path, ModFileType::Zip);
        let mod_b = test_utils::make_mod("ModB", mod_b_path, ModFileType::Zip);
        get_mod_paths(&config.base_path, &mod_a).unwrap();
        get_mod_paths(&config.base_path, &mod_b).unwrap();

        remove_staged_mod(&config.base_path, &"ModA".to_string()).unwrap();

        let staging_dir = get_staging_dir(&config.base_path);
        assert!(!staging_dir.join("ModA").exists());
        assert!(staging_dir.join("ModB/r6/tweaks/b.yaml").exists());

        let staged_map = load_stage_file(&staging_dir).unwrap();
        assert!(!staged_map.contains_key("ModA"));
        assert!(staged_map.contains_key("ModB"));
    }

    #[test]
    fn clear_staged_mod_clears_all_staged_mods_and_empties_json() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_a_path = config.base_path.join("ModA.zip");
        let mod_b_path = config.base_path.join("ModB.zip");
        test_utils::create_test_zip(&mod_a_path, &[("archive/pc/mod/a.archive", "a")]);
        test_utils::create_test_zip(&mod_b_path, &[("r6/tweaks/b.yaml", "b")]);

        let mod_a = test_utils::make_mod("ModA", mod_a_path, ModFileType::Zip);
        let mod_b = test_utils::make_mod("ModB", mod_b_path, ModFileType::Zip);
        get_mod_paths(&config.base_path, &mod_a).unwrap();
        get_mod_paths(&config.base_path, &mod_b).unwrap();

        clear_staged_mod(&config.base_path).unwrap();

        let staging_dir = get_staging_dir(&config.base_path);
        assert!(!staging_dir.join("ModA").exists());
        assert!(!staging_dir.join("ModB").exists());

        let staged_map = load_stage_file(&staging_dir).unwrap();
        assert!(staged_map.is_empty());
    }
}