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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extractors::ModFileType;
    use crate::test_utils::{clone_config, create_test_zip, make_mod, setup_test_env};
    use tauri::async_runtime::block_on;

    #[test]
    fn create_collection_adds_empty_entry_and_errors_on_duplicate() {
        let (_tmp, config) = setup_test_env();

        block_on(create_collection(clone_config(&config), "Core".to_string())).unwrap();

        let loaded = load_collections(&get_collection_file(&config.base_path)).unwrap();
        assert!(loaded.contains_key("Core"));
        assert!(loaded["Core"].is_empty());

        let dup = block_on(create_collection(clone_config(&config), "Core".to_string()));
        assert!(dup.is_err());
    }

    #[test]
    fn rename_collection_renames_target_and_validates_errors() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "OldName".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Other".to_string())).unwrap();
        add_mod_to_collection(&config, &"OldName".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Other".to_string(), &mod_b).unwrap();

        // Error when target name already exists; must not mutate anything
        let err_taken = block_on(rename_collection(
            clone_config(&config),
            "OldName".to_string(),
            "Other".to_string(),
        ));
        assert!(err_taken.is_err());
        let after_taken = load_collections(&get_collection_file(&config.base_path)).unwrap();
        assert_eq!(after_taken["OldName"].len(), 1);
        assert_eq!(after_taken["Other"].len(), 1);

        // Error when source collection does not exist
        let err_missing = block_on(rename_collection(
            clone_config(&config),
            "DoesNotExist".to_string(),
            "Fresh".to_string(),
        ));
        assert!(err_missing.is_err());

        // Successful rename keeps mods intact and leaves other collections untouched
        block_on(rename_collection(
            clone_config(&config),
            "OldName".to_string(),
            "NewName".to_string(),
        ))
        .unwrap();

        let after_rename = load_collections(&get_collection_file(&config.base_path)).unwrap();
        assert!(!after_rename.contains_key("OldName"));
        assert_eq!(after_rename["NewName"].len(), 1);
        assert_eq!(after_rename["NewName"][0].name, "ModA");
        assert_eq!(after_rename["Other"].len(), 1);
        assert_eq!(after_rename["Other"][0].name, "ModB");
    }

    #[test]
    fn delete_collection_removes_only_target_collection() {
        let (_tmp, config) = setup_test_env();
        block_on(create_collection(clone_config(&config), "ToDelete".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Keep".to_string())).unwrap();

        block_on(delete_collection(
            clone_config(&config),
            "ToDelete".to_string(),
        ))
        .unwrap();

        let names = get_all_collection_names(&config).unwrap();
        assert_eq!(names, vec!["Keep".to_string()]);
    }

    #[test]
    fn get_all_collection_names_returns_empty_when_missing_and_lists_all_when_present() {
        let (_tmp, config) = setup_test_env();
        assert!(get_all_collection_names(&config).unwrap().is_empty());

        block_on(create_collection(clone_config(&config), "Alpha".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Beta".to_string())).unwrap();

        let mut names = get_all_collection_names(&config).unwrap();
        names.sort();
        assert_eq!(names, vec!["Alpha".to_string(), "Beta".to_string()]);
    }

    #[test]
    fn get_collection_returns_only_mods_in_requested_collection() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &mod_b).unwrap();

        let col1 = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        assert_eq!(col1.name, "Col1");
        let col1_names: Vec<String> = col1.mods.into_iter().map(|m| m.name).collect();
        assert_eq!(col1_names, vec!["ModA".to_string()]);

        let missing = block_on(get_collection(clone_config(&config), "Unknown".to_string())).unwrap();
        assert!(missing.mods.is_empty());
    }

    #[test]
    fn get_all_collection_of_mod_returns_only_matching_collections() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);

        for name in ["Col1", "Col2", "Col3"] {
            block_on(create_collection(clone_config(&config), name.to_string())).unwrap();
        }
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Col3".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &mod_b).unwrap();

        let mut found = get_all_collection_of_mod(&config, &mod_a).unwrap();
        found.sort();
        assert_eq!(found, vec!["Col1".to_string(), "Col3".to_string()]);
    }

    #[test]
    fn add_mod_to_collection_adds_mod_and_ignores_duplicate() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Core".to_string())).unwrap();
        add_mod_to_collection(&config, &"Core".to_string(), &mod_a).unwrap();
        // Calling again must return Ok and not duplicate the mod
        add_mod_to_collection(&config, &"Core".to_string(), &mod_a).unwrap();

        let col = block_on(get_collection(clone_config(&config), "Core".to_string())).unwrap();
        assert_eq!(col.mods.len(), 1);
        assert_eq!(col.mods[0].name, "ModA");
    }

    #[test]
    fn add_folder_to_collection_recursively_adds_and_skips_existing() {
        let (_tmp, config) = setup_test_env();
        let folder_path = config.base_path.join("Pack");
        let sub_path = folder_path.join("Nested");
        std::fs::create_dir_all(&sub_path).unwrap();

        let mod_top_path = folder_path.join("TopMod.zip");
        let mod_sub_path = sub_path.join("SubMod.zip");
        let mod_dup_path = sub_path.join("AlreadyIn.zip");
        create_test_zip(&mod_top_path, &[("r6/scripts/top.reds", "top")]);
        create_test_zip(&mod_sub_path, &[("r6/scripts/sub.reds", "sub")]);
        create_test_zip(&mod_dup_path, &[("r6/scripts/dup.reds", "dup")]);

        block_on(create_collection(clone_config(&config), "AllMods".to_string())).unwrap();
        let existing = make_mod("AlreadyIn", mod_dup_path.clone(), ModFileType::Zip);
        add_mod_to_collection(&config, &"AllMods".to_string(), &existing).unwrap();

        let folder = Folder {
            name: "Pack".to_string(),
            path: folder_path,
        };
        block_on(add_folder_to_collection(
            clone_config(&config),
            "AllMods".to_string(),
            folder,
        ))
        .unwrap();

        let col = block_on(get_collection(clone_config(&config), "AllMods".to_string())).unwrap();
        let mut names: Vec<String> = col.mods.into_iter().map(|m| m.name).collect();
        names.sort();
        assert_eq!(
            names,
            vec![
                "AlreadyIn".to_string(),
                "SubMod".to_string(),
                "TopMod".to_string()
            ]
        );
    }

    #[test]
    fn remove_from_collection_removes_only_given_mod_from_given_collection() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_b).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &mod_a).unwrap();

        block_on(remove_from_collection(
            clone_config(&config),
            "Col1".to_string(),
            mod_a.clone(),
        ))
        .unwrap();

        let col1 = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        let col2 = block_on(get_collection(clone_config(&config), "Col2".to_string())).unwrap();
        assert_eq!(col1.mods.len(), 1);
        assert_eq!(col1.mods[0].name, "ModB");
        assert_eq!(col2.mods.len(), 1);
        assert_eq!(col2.mods[0].name, "ModA");
    }

    #[test]
    fn update_mod_name_in_collections_updates_whole_mod_in_all_collections() {
        let (_tmp, config) = setup_test_env();
        let old_mod = make_mod("OldMod", config.base_path.join("OldMod.zip"), ModFileType::Zip);
        let untouched = make_mod("KeepMe", config.base_path.join("KeepMe.zip"), ModFileType::Zip);
        let new_mod = make_mod(
            "RenamedMod",
            config.base_path.join("sub/RenamedMod.7z"),
            ModFileType::SevenZ,
        );

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &old_mod).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &untouched).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &old_mod).unwrap();

        update_mod_name_in_collections(&config, &old_mod, &new_mod).unwrap();

        let col1 = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        let col2 = block_on(get_collection(clone_config(&config), "Col2".to_string())).unwrap();

        let updated1 = col1.mods.iter().find(|m| m.name == "RenamedMod").unwrap();
        assert_eq!(updated1.path, new_mod.path);
        assert!(matches!(updated1.file_type, ModFileType::SevenZ));
        assert!(col1.mods.iter().any(|m| m.name == "KeepMe"));

        assert_eq!(col2.mods.len(), 1);
        assert_eq!(col2.mods[0].name, "RenamedMod");
        assert_eq!(col2.mods[0].path, new_mod.path);
        assert!(matches!(col2.mods[0].file_type, ModFileType::SevenZ));
    }

    #[test]
    fn remove_from_all_collections_removes_mod_everywhere() {
        let (_tmp, config) = setup_test_env();
        let mod_a = make_mod("ModA", config.base_path.join("ModA.zip"), ModFileType::Zip);
        let mod_b = make_mod("ModB", config.base_path.join("ModB.zip"), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_a).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_b).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &mod_a).unwrap();

        remove_from_all_collections(&config, &mod_a).unwrap();

        let col1 = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        let col2 = block_on(get_collection(clone_config(&config), "Col2".to_string())).unwrap();
        assert_eq!(col1.mods.len(), 1);
        assert_eq!(col1.mods[0].name, "ModB");
        assert!(col2.mods.is_empty());
    }
}