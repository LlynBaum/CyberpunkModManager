use std::collections::HashMap;
use std::fs::{create_dir_all, remove_dir_all, remove_file};
use std::path::PathBuf;
use crate::extractors::get_archive_provider;
use crate::mods_library::Mod;

const VALID_ROOTS: [&str; 6] = ["archive", "r6", "bin", "red4ext", "mods", "engine"];
const IGNORED_ROOT_EXTS: [&str; 7] = ["txt", "md", "png", "jpg", "jpeg", "pdf", "url"];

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
    let files: Vec<PathBuf> = filter_ignored_root_files(&mod_staging_path, files)?;
    let result = unwrap_wrapper_folder(&mod_staging_path, files)?;

    if let Err(err) = validate_mod(&result) {
        remove_dir_all(&mod_staging_path).map_err(|e| e.to_string())?;
        return Err(err);
    }

    add_to_stage_list(stating_path, &mod_file.name, &result)?;
    Ok(result)
}

fn filter_ignored_root_files(mod_staging_path: &PathBuf, files: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    let mut result = vec![];
    for file in files {
        if file.components().count() == 1 {
            // Mod authors sometimes include at the root of the zip file some README or similar things. We don't need them, so we ignore them
            let ext = file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
            if ext.as_deref().is_some_and(|e| IGNORED_ROOT_EXTS.contains(&e)) {
                remove_file(mod_staging_path.join(&file)).map_err(|e| e.to_string())?;
                continue;
            }
        }
        result.push(file);
    }
    Ok(result)
}

fn unwrap_wrapper_folder(mod_staging_path: &PathBuf, files: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    // 1. Check that every file is inside the same single top-level folder
    let Some(first_comp) = files.first().and_then(|f| f.components().next()) else {
        return Ok(files);
    };

    let wrapper = first_comp.as_os_str().to_os_string();
    let wrapper_lower = wrapper.to_string_lossy().to_ascii_lowercase();

    if VALID_ROOTS.contains(&wrapper_lower.as_str()) {
        return Ok(files);
    }

    let all_in_same_wrapper = files.iter().all(|f| {
        f.components().count() >= 2
            && f.components().next().is_some_and(|c| c.as_os_str() == wrapper)
    });

    if !all_in_same_wrapper {
        return Ok(files);
    }

    // 2. Only unwrap if there's actually a valid root folder right inside the wrapper
    let has_valid_inner_root = files.iter().any(|f| f.components().nth(1).is_some_and(|c| {
        let name = c.as_os_str().to_string_lossy().to_ascii_lowercase();
        VALID_ROOTS.contains(&name.as_str())
    }));

    if !has_valid_inner_root {
        return Ok(files);
    }

    // 3. Move everything inside <wrapper>/ up to mod_staging_path
    // Rename wrapper to a temp name first so nested name collisions can't happen
    let wrapper_path = mod_staging_path.join(&wrapper);
    let tmp_path = mod_staging_path.join(".unwrap_tmp");
    std::fs::rename(&wrapper_path, &tmp_path).map_err(|e| e.to_string())?;

    for entry in tmp_path.read_dir().map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let dest = mod_staging_path.join(entry.file_name());
        std::fs::rename(&entry.path(), &dest).map_err(|e| e.to_string())?;
    }
    remove_dir_all(&tmp_path).map_err(|e| e.to_string())?;

    // 4. Strip the wrapper prefix from every tracked relative path
    let stripped = files
        .into_iter()
        .map(|f| f.strip_prefix(&wrapper).map(|p| p.to_path_buf()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // 5. Filter again in case there was a README/image inside the wrapper folder
    filter_ignored_root_files(mod_staging_path, stripped)
}

fn validate_mod(files: &Vec<PathBuf>) -> Result<(), String> {

    if files.is_empty() {
        return Err("Mod does not contain any files that can be installed".to_string());
    }

    for file in files {
        if file.components().count() < 2 {
            return Err(format!("Invalid path '{}' — expected archive, r6, bin, red4ext, mods, or engine", file.display()));
        }

        if let Some(first) = file.components().next() {
            let top_folder = first.as_os_str().to_string_lossy().to_ascii_lowercase();
            if !VALID_ROOTS.contains(&top_folder.as_str()) {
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
    fn get_mod_paths_unwraps_single_wrapper_folder_and_moves_files_to_staging_root() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_path = config.base_path.join("WrappedMod.zip");
        test_utils::create_test_zip(
            &mod_path,
            &[
                ("MyModWrapper/archive/pc/mod/a.archive", "archive-bytes"),
                ("MyModWrapper/r6/scripts/a.reds", "script-bytes"),
            ],
        );

        let mod_file = test_utils::make_mod("WrappedMod", mod_path, ModFileType::Zip);
        let paths = get_mod_paths(&config.base_path, &mod_file).unwrap();

        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&PathBuf::from("archive/pc/mod/a.archive")));
        assert!(paths.contains(&PathBuf::from("r6/scripts/a.reds")));

        let mod_stage_dir = get_staging_dir(&config.base_path).join("WrappedMod");
        assert_eq!(
            std::fs::read_to_string(mod_stage_dir.join("archive/pc/mod/a.archive")).unwrap(),
            "archive-bytes"
        );
        assert_eq!(
            std::fs::read_to_string(mod_stage_dir.join("r6/scripts/a.reds")).unwrap(),
            "script-bytes"
        );
        assert!(!mod_stage_dir.join("MyModWrapper").exists());
        assert!(!mod_stage_dir.join(".unwrap_tmp").exists());

        let staged_map = load_stage_file(&get_staging_dir(&config.base_path)).unwrap();
        assert_eq!(staged_map.get("WrappedMod"), Some(&paths));
    }

    #[test]
    fn get_mod_paths_unwraps_wrapper_folder_and_ignores_readme_outside_and_inside() {
        let (_temp, config) = test_utils::setup_test_env();
        let mod_path = config.base_path.join("WrappedWithDocs.zip");
        test_utils::create_test_zip(
            &mod_path,
            &[
                ("README.txt", "outer readme"),
                ("SomeMod_v2/README.md", "inner readme"),
                ("SomeMod_v2/preview.png", "inner image"),
                ("SomeMod_v2/archive/pc/mod/cool.archive", "mod-bytes"),
            ],
        );

        let mod_file = test_utils::make_mod("WrappedWithDocs", mod_path, ModFileType::Zip);
        let paths = get_mod_paths(&config.base_path, &mod_file).unwrap();

        assert_eq!(paths, vec![PathBuf::from("archive/pc/mod/cool.archive")]);

        let mod_stage_dir = get_staging_dir(&config.base_path).join("WrappedWithDocs");
        assert!(mod_stage_dir.join("archive/pc/mod/cool.archive").exists());
        assert!(!mod_stage_dir.join("README.txt").exists());
        assert!(!mod_stage_dir.join("README.md").exists());
        assert!(!mod_stage_dir.join("preview.png").exists());
        assert!(!mod_stage_dir.join("SomeMod_v2").exists());
    }

    #[test]
    fn get_mod_paths_errors_on_invalid_structure_and_cleans_up_staging() {
        let invalid_cases: &[(&str, &[(&str, &str)])] = &[
            ("unknown_top_folder_without_valid_root", &[("RandomFolder/not_a_root/a.archive", "data")]),
            (
                "multiple_wrapper_folders",
                &[
                    ("OptionA/archive/pc/mod/a.archive", "a"),
                    ("OptionB/archive/pc/mod/b.archive", "b"),
                ],
            ),
            (
                "wrapper_with_loose_non_ignored_file",
                &[
                    ("MyModWrapper/archive/pc/mod/a.archive", "a"),
                    ("MyModWrapper/unexpected.dll", "bad"),
                ],
            ),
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