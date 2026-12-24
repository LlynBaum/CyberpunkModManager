use std::path::{PathBuf};
use serde::{Deserialize, Serialize};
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
    root_folder(&app_config)
}

fn root_folder(app_config: &AppConfig) -> Folder {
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
pub async fn scan_mods_in_folder_for_nexus_id(app_config: AppConfig, folder: Folder, recursive: bool) -> Result<(), String> {
    scan_nexus_id_for_mods_in_folder(&app_config, &folder, recursive)
}

#[tauri::command]
pub async fn scan_mod_for_nexus_id(app_config: AppConfig, mod_file: Mod) -> Result<(), String> {
    if let Some(id) = nexus::extract_nexus_id(&mod_file.path) {
        nexus::set_nexus_mod_id_internal(&app_config, &mod_file.name, &Some(id))?;
    }

    Ok(())
}

fn scan_nexus_id_for_mods_in_folder(app_config: &AppConfig, folder: &Folder, recursive: bool) -> Result<(), String> {
    let items = load_items_from_folder(&folder)?;

    for item in items {
        match item {
            LibraryItem::Folder(f) => {
                if recursive {
                    scan_nexus_id_for_mods_in_folder(app_config, &f, recursive)?;
                }
            }
            LibraryItem::Mod(m) => {
                if let Some(id) = nexus::extract_nexus_id(&m.path) {
                    nexus::set_nexus_mod_id_internal(&app_config, &m.name, &Some(id))?;
                }
            }
        }
    }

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
    for_each_mod_in_folder(&folder, &mut |m| nexus::set_nexus_mod_id_internal(&app_config, &m.name, &None))?; // None -> remove mod from list
    std::fs::remove_dir_all(&folder.path).map_err(|e| e.to_string())?;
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
        "7z" =>  ModFileType::SevenZ,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::{create_collection, get_collection};
    use crate::nexus::{get_nexus_mod_ids, set_nexus_mod_id_internal};
    use crate::staging::get_staging_dir;
    use crate::test_utils::{
        clone_config, create_test_7z, create_test_zip, make_mod, setup_test_env,
    };
    use tauri::async_runtime::block_on;

    #[test]
    fn load_items_from_folder_handles_folders_archives_hidden_and_unknown_files() {
        let (_tmp, config) = setup_test_env();
        let root = get_root_folder(clone_config(&config));

        std::fs::create_dir_all(root.path.join("Clothing")).unwrap();
        std::fs::create_dir_all(root.path.join(".staging")).unwrap();
        std::fs::write(root.path.join(".collections.json"), "{}").unwrap();
        std::fs::write(root.path.join("readme.txt"), "ignore").unwrap();
        std::fs::write(root.path.join("no_extension"), "ignore").unwrap();
        std::fs::write(root.path.join("ArchiveZip.zip"), "zip").unwrap();
        std::fs::write(root.path.join("ArchiveRar.rar"), "rar").unwrap();
        std::fs::write(root.path.join("Archive7z.7z"), "7z").unwrap();

        let items = load_items_from_folder(&root).unwrap();
        assert_eq!(items.len(), 4);

        let mut found_folder = false;
        let mut found_zip = false;
        let mut found_rar = false;
        let mut found_7z = false;

        for item in items {
            match item {
                LibraryItem::Folder(f) => {
                    assert_eq!(f.name, "Clothing");
                    assert_eq!(f.path, root.path.join("Clothing"));
                    assert!(f.path.is_absolute());
                    found_folder = true;
                }
                LibraryItem::Mod(m) => {
                    assert!(m.path.is_absolute());
                    match m.name.as_str() {
                        "ArchiveZip" => {
                            assert!(matches!(m.file_type, ModFileType::Zip));
                            assert_eq!(m.path, root.path.join("ArchiveZip.zip"));
                            found_zip = true;
                        }
                        "ArchiveRar" => {
                            assert!(matches!(m.file_type, ModFileType::Rar));
                            assert_eq!(m.path, root.path.join("ArchiveRar.rar"));
                            found_rar = true;
                        }
                        "Archive7z" => {
                            assert!(matches!(m.file_type, ModFileType::SevenZ));
                            assert_eq!(m.path, root.path.join("Archive7z.7z"));
                            found_7z = true;
                        }
                        other => panic!("unexpected mod loaded: {}", other),
                    }
                }
            }
        }

        assert!(found_folder && found_zip && found_rar && found_7z);
    }

    #[test]
    fn import_mod_archive_moves_file_stores_nexus_id_and_rejects_non_file() {
        let (tmp, config) = setup_test_env();
        let root = get_root_folder(clone_config(&config));
        let downloads = tmp.path().join("downloads");
        std::fs::create_dir_all(&downloads).unwrap();

        // Reject directory / non-file
        let err = block_on(import_mod_archive(
            clone_config(&config),
            root.clone(),
            downloads.clone(),
        ));
        assert!(err.is_err());

        // Import Nexus-named archive
        let archive_src = downloads.join("redscript-1511-0-5-32-1729621740.zip");
        create_test_zip(&archive_src, &[("r6/scripts/test.reds", "code")]);

        block_on(import_mod_archive(
            clone_config(&config),
            root.clone(),
            archive_src.clone(),
        ))
        .unwrap();

        let expected_dest = root.path.join("redscript-1511-0-5-32-1729621740.zip");
        assert!(!archive_src.exists());
        assert!(expected_dest.exists());

        let nexus_ids = block_on(get_nexus_mod_ids(clone_config(&config))).unwrap();
        assert_eq!(
            nexus_ids.get("redscript-1511-0-5-32-1729621740"),
            Some(&"1511".to_string())
        );
    }

    #[test]
    fn update_mod_archive_replaces_content_keeps_name_updates_extension_reinstalls_and_updates_collections() {
        let (tmp, config) = setup_test_env();
        let downloads = tmp.path().join("downloads");
        std::fs::create_dir_all(&downloads).unwrap();

        let existing_path = config.base_path.join("MyCustomMod.zip");
        create_test_zip(&existing_path, &[("r6/scripts/old_v1.reds", "version 1")]);
        let existing_mod = make_mod("MyCustomMod", existing_path.clone(), ModFileType::Zip);

        // Add to collection and install it
        block_on(create_collection(clone_config(&config), "Core".to_string())).unwrap();
        add_mod_to_collection(&config, &"Core".to_string(), &existing_mod).unwrap();
        install_mod_internal(&config, &existing_mod).unwrap();
        assert!(config.game_path.join("r6/scripts/old_v1.reds").exists());

        // Prepare new .7z archive with a different filename
        let new_archive = downloads.join("SomeNewRelease-4242-2-0-1729621740.7z");
        create_test_7z(
            &new_archive,
            &[("r6/scripts/new_v2.reds", "version 2 from 7z")],
        );

        block_on(update_mod_archive(
            clone_config(&config),
            existing_mod.clone(),
            new_archive.clone(),
        ))
        .unwrap();

        let updated_path = config.base_path.join("MyCustomMod.7z");
        assert!(!existing_path.exists());
        assert!(!new_archive.exists());
        assert!(updated_path.exists());

        // Old deployed file removed, new file deployed with new content
        assert!(!config.game_path.join("r6/scripts/old_v1.reds").exists());
        let deployed_new = config.game_path.join("r6/scripts/new_v2.reds");
        assert!(deployed_new.exists());
        assert_eq!(
            std::fs::read_to_string(&deployed_new).unwrap(),
            "version 2 from 7z"
        );

        // Collection updated with new path and SevenZ file type, keeping mod name
        let col = block_on(get_collection(clone_config(&config), "Core".to_string())).unwrap();
        assert_eq!(col.mods.len(), 1);
        assert_eq!(col.mods[0].name, "MyCustomMod");
        assert_eq!(col.mods[0].path, updated_path);
        assert!(matches!(col.mods[0].file_type, ModFileType::SevenZ));
    }

    #[test]
    fn update_mod_archive_same_filename_replaces_content() {
        let (tmp, config) = setup_test_env();
        let downloads = tmp.path().join("downloads");
        std::fs::create_dir_all(&downloads).unwrap();

        let existing_path = config.base_path.join("SameName.zip");
        create_test_zip(&existing_path, &[("r6/scripts/mod.reds", "v1")]);
        let existing_mod = make_mod("SameName", existing_path.clone(), ModFileType::Zip);
        install_mod_internal(&config, &existing_mod).unwrap();

        let new_archive = downloads.join("SameName.zip");
        create_test_zip(&new_archive, &[("r6/scripts/mod.reds", "v2")]);

        block_on(update_mod_archive(
            clone_config(&config),
            existing_mod,
            new_archive,
        ))
        .unwrap();

        assert!(existing_path.exists());
        assert_eq!(
            std::fs::read_to_string(config.game_path.join("r6/scripts/mod.reds")).unwrap(),
            "v2"
        );
    }

    #[test]
    fn update_mod_archive_errors_on_conflict_or_non_file() {
        let (tmp, config) = setup_test_env();
        let downloads = tmp.path().join("downloads");
        std::fs::create_dir_all(&downloads).unwrap();

        let existing_path = config.base_path.join("ModA.zip");
        let conflicting_existing = config.base_path.join("OtherMod.zip");
        create_test_zip(&existing_path, &[("r6/scripts/a.reds", "a")]);
        create_test_zip(&conflicting_existing, &[("r6/scripts/other.reds", "other")]);
        let existing_mod = make_mod("ModA", existing_path.clone(), ModFileType::Zip);

        // Non-file (directory) should fail
        let err_dir = block_on(update_mod_archive(
            clone_config(&config),
            existing_mod.clone(),
            downloads.clone(),
        ));
        assert!(err_dir.is_err());

        // Non-existent file should fail
        let err_missing = block_on(update_mod_archive(
            clone_config(&config),
            existing_mod.clone(),
            downloads.join("missing.zip"),
        ));
        assert!(err_missing.is_err());

        // Importing a file whose filename already exists in target folder should fail
        let conflict_src = downloads.join("OtherMod.zip");
        create_test_zip(&conflict_src, &[("r6/scripts/new.reds", "new")]);
        let err_conflict = block_on(update_mod_archive(
            clone_config(&config),
            existing_mod,
            conflict_src.clone(),
        ));
        assert!(err_conflict.is_err());
        assert!(existing_path.exists());
        assert!(conflicting_existing.exists());
        assert!(conflict_src.exists());
    }

    #[test]
    fn move_mod_moves_file_updates_collections_and_errors_on_conflict() {
        let (_tmp, config) = setup_test_env();
        let target_dir = config.base_path.join("Target");
        std::fs::create_dir_all(&target_dir).unwrap();
        let target_folder = Folder {
            name: "Target".to_string(),
            path: target_dir.clone(),
        };

        let mod_path = config.base_path.join("Movable.zip");
        create_test_zip(&mod_path, &[("r6/scripts/m.reds", "m")]);
        let mod_file = make_mod("Movable", mod_path.clone(), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_file).unwrap();

        block_on(move_mod(
            clone_config(&config),
            mod_file.clone(),
            target_folder.clone(),
        ))
        .unwrap();

        let moved_path = target_dir.join("Movable.zip");
        assert!(!mod_path.exists());
        assert!(moved_path.exists());

        let col = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        assert_eq!(col.mods.len(), 1);
        assert_eq!(col.mods[0].path, moved_path);

        // Moving another file with the same name to the same target folder must fail
        create_test_zip(&mod_path, &[("r6/scripts/dup.reds", "dup")]);
        let dup_mod = make_mod("Movable", mod_path.clone(), ModFileType::Zip);
        let err = block_on(move_mod(
            clone_config(&config),
            dup_mod,
            target_folder,
        ));
        assert!(err.is_err());
        assert!(mod_path.exists());
        assert!(moved_path.exists());
    }

    #[test]
    fn rename_mod_archive_internal_renames_updates_metadata_and_blocks_when_deployed() {
        let (_tmp, config) = setup_test_env();
        let mod_path = config.base_path.join("OldMod.zip");
        create_test_zip(&mod_path, &[("r6/scripts/x.reds", "x")]);
        let mod_file = make_mod("OldMod", mod_path.clone(), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_file).unwrap();
        set_nexus_mod_id_internal(&config, &"OldMod".to_string(), &Some("1234".to_string()))
            .unwrap();

        // While deployed, rename must error and leave everything unchanged
        install_mod_internal(&config, &mod_file).unwrap();
        let err = rename_mod_archive_internal(&config, &mod_file, &"NewMod".to_string());
        assert!(err.is_err());
        assert!(mod_path.exists());
        assert!(!config.base_path.join("NewMod.zip").exists());
        let nexus_ids = block_on(get_nexus_mod_ids(clone_config(&config))).unwrap();
        assert_eq!(nexus_ids.get("OldMod"), Some(&"1234".to_string()));

        // After uninstalling, rename succeeds, preserves extension, updates collection & nexus map
        uninstall_mod_internal(&config, &mod_file).unwrap();
        let renamed =
            rename_mod_archive_internal(&config, &mod_file, &"NewMod".to_string()).unwrap();

        let expected_path = config.base_path.join("NewMod.zip");
        assert!(!mod_path.exists());
        assert!(expected_path.exists());
        assert_eq!(renamed.name, "NewMod");
        assert_eq!(renamed.path, expected_path);
        assert!(matches!(renamed.file_type, ModFileType::Zip));

        let col = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        assert_eq!(col.mods.len(), 1);
        assert_eq!(col.mods[0].name, "NewMod");
        assert_eq!(col.mods[0].path, expected_path);

        let nexus_ids = block_on(get_nexus_mod_ids(clone_config(&config))).unwrap();
        assert!(!nexus_ids.contains_key("OldMod"));
        assert_eq!(nexus_ids.get("NewMod"), Some(&"1234".to_string()));
    }

    #[test]
    fn delete_mod_archive_blocks_when_deployed_and_cleans_up_when_uninstalled() {
        let (_tmp, config) = setup_test_env();
        let mod_path = config.base_path.join("DeleteMe.zip");
        create_test_zip(&mod_path, &[("r6/scripts/d.reds", "d")]);
        let mod_file = make_mod("DeleteMe", mod_path.clone(), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_file).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &mod_file).unwrap();
        set_nexus_mod_id_internal(&config, &"DeleteMe".to_string(), &Some("555".to_string()))
            .unwrap();

        // While deployed, delete must fail and leave file, collections, and nexus id intact
        install_mod_internal(&config, &mod_file).unwrap();
        let err = block_on(delete_mod_archive(clone_config(&config), mod_file.clone()));
        assert!(err.is_err());
        assert!(mod_path.exists());
        assert_eq!(get_all_collection_of_mod(&config, &mod_file).unwrap().len(), 2);
        assert!(block_on(get_nexus_mod_ids(clone_config(&config)))
            .unwrap()
            .contains_key("DeleteMe"));

        // After uninstall, delete removes archive, collection entries, and nexus id
        uninstall_mod_internal(&config, &mod_file).unwrap();
        block_on(delete_mod_archive(clone_config(&config), mod_file.clone())).unwrap();

        assert!(!mod_path.exists());
        assert!(get_all_collection_of_mod(&config, &mod_file)
            .unwrap()
            .is_empty());
        assert!(!block_on(get_nexus_mod_ids(clone_config(&config)))
            .unwrap()
            .contains_key("DeleteMe"));
    }

    #[test]
    fn create_folder_creates_directory_inside_parent() {
        let (_tmp, config) = setup_test_env();
        let root = get_root_folder(clone_config(&config));

        block_on(create_folder(root.clone(), "Gameplay".to_string())).unwrap();

        let created = root.path.join("Gameplay");
        assert!(created.exists());
        assert!(created.is_dir());
    }

    #[test]
    fn delete_folder_blocks_if_any_nested_mod_deployed_and_cleans_up_recursively_otherwise() {
        let (_tmp, config) = setup_test_env();
        let folder_path = config.base_path.join("Pack");
        let sub_path = folder_path.join("Sub");
        std::fs::create_dir_all(&sub_path).unwrap();

        let mod_top_path = folder_path.join("TopMod.zip");
        let mod_sub_path = sub_path.join("SubMod.zip");
        let mod_outside_path = config.base_path.join("Outside.zip");
        create_test_zip(&mod_top_path, &[("r6/scripts/top.reds", "top")]);
        create_test_zip(&mod_sub_path, &[("r6/scripts/sub.reds", "sub")]);
        create_test_zip(&mod_outside_path, &[("r6/scripts/out.reds", "out")]);

        let mod_top = make_mod("TopMod", mod_top_path.clone(), ModFileType::Zip);
        let mod_sub = make_mod("SubMod", mod_sub_path.clone(), ModFileType::Zip);
        let mod_outside = make_mod("Outside", mod_outside_path.clone(), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_top).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_sub).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_outside).unwrap();

        set_nexus_mod_id_internal(&config, &"TopMod".to_string(), &Some("101".to_string()))
            .unwrap();
        set_nexus_mod_id_internal(&config, &"SubMod".to_string(), &Some("102".to_string()))
            .unwrap();
        set_nexus_mod_id_internal(&config, &"Outside".to_string(), &Some("103".to_string()))
            .unwrap();

        let folder = Folder {
            name: "Pack".to_string(),
            path: folder_path.clone(),
        };

        // Deploy a nested mod -> delete_folder must fail and touch nothing
        install_mod_internal(&config, &mod_sub).unwrap();
        let err = block_on(delete_folder(clone_config(&config), folder.clone()));
        assert!(err.is_err());
        assert!(folder_path.exists());
        assert!(mod_top_path.exists());
        assert!(mod_sub_path.exists());
        assert_eq!(
            block_on(get_collection(clone_config(&config), "Col1".to_string()))
                .unwrap()
                .mods
                .len(),
            3
        );

        // Uninstall nested mod -> delete_folder deletes folder, mods, collection entries & nexus IDs
        uninstall_mod_internal(&config, &mod_sub).unwrap();
        block_on(delete_folder(clone_config(&config), folder)).unwrap();

        assert!(!folder_path.exists());
        assert!(mod_outside_path.exists());

        let col = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        assert_eq!(col.mods.len(), 1);
        assert_eq!(col.mods[0].name, "Outside");

        let nexus_ids = block_on(get_nexus_mod_ids(clone_config(&config))).unwrap();
        assert!(!nexus_ids.contains_key("TopMod"));
        assert!(!nexus_ids.contains_key("SubMod"));
        assert_eq!(nexus_ids.get("Outside"), Some(&"103".to_string()));
    }

    #[test]
    fn rename_folder_updates_nested_mods_in_collections_and_blocks_when_deployed() {
        let (_tmp, config) = setup_test_env();
        let old_folder_path = config.base_path.join("OldFolder");
        let sub_path = old_folder_path.join("Nested");
        std::fs::create_dir_all(&sub_path).unwrap();

        let mod_top_path = old_folder_path.join("Top.zip");
        let mod_sub_path = sub_path.join("Deep.zip");
        create_test_zip(&mod_top_path, &[("r6/scripts/top.reds", "top")]);
        create_test_zip(&mod_sub_path, &[("r6/scripts/deep.reds", "deep")]);

        let mod_top = make_mod("Top", mod_top_path.clone(), ModFileType::Zip);
        let mod_sub = make_mod("Deep", mod_sub_path.clone(), ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_top).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &mod_sub).unwrap();

        let folder = Folder {
            name: "OldFolder".to_string(),
            path: old_folder_path.clone(),
        };

        // Deploying nested mod blocks folder rename without mutating disk or collections
        install_mod_internal(&config, &mod_sub).unwrap();
        let err = block_on(rename_folder(
            clone_config(&config),
            folder.clone(),
            "NewFolder".to_string(),
        ));
        assert!(err.is_err());
        assert!(old_folder_path.exists());
        assert!(!config.base_path.join("NewFolder").exists());

        // Uninstall and rename
        uninstall_mod_internal(&config, &mod_sub).unwrap();
        block_on(rename_folder(
            clone_config(&config),
            folder,
            "NewFolder".to_string(),
        ))
        .unwrap();

        let new_folder_path = config.base_path.join("NewFolder");
        assert!(!old_folder_path.exists());
        assert!(new_folder_path.join("Top.zip").exists());
        assert!(new_folder_path.join("Nested/Deep.zip").exists());

        let col = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        let top_entry = col.mods.iter().find(|m| m.name == "Top").unwrap();
        let deep_entry = col.mods.iter().find(|m| m.name == "Deep").unwrap();
        assert_eq!(top_entry.path, new_folder_path.join("Top.zip"));
        assert_eq!(deep_entry.path, new_folder_path.join("Nested/Deep.zip"));
    }

    #[test]
    fn delete_all_mods_from_collections_removes_folder_mods_from_every_collection() {
        let (_tmp, config) = setup_test_env();
        let folder_path = config.base_path.join("Group");
        let sub_path = folder_path.join("Inner");
        std::fs::create_dir_all(&sub_path).unwrap();

        let m1_path = folder_path.join("M1.zip");
        let m2_path = sub_path.join("M2.zip");
        let outside_path = config.base_path.join("Outside.zip");
        create_test_zip(&m1_path, &[("r6/scripts/m1.reds", "1")]);
        create_test_zip(&m2_path, &[("r6/scripts/m2.reds", "2")]);
        create_test_zip(&outside_path, &[("r6/scripts/out.reds", "3")]);

        let m1 = make_mod("M1", m1_path, ModFileType::Zip);
        let m2 = make_mod("M2", m2_path, ModFileType::Zip);
        let outside = make_mod("Outside", outside_path, ModFileType::Zip);

        block_on(create_collection(clone_config(&config), "Col1".to_string())).unwrap();
        block_on(create_collection(clone_config(&config), "Col2".to_string())).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &m1).unwrap();
        add_mod_to_collection(&config, &"Col1".to_string(), &outside).unwrap();
        add_mod_to_collection(&config, &"Col2".to_string(), &m2).unwrap();

        let folder = Folder {
            name: "Group".to_string(),
            path: folder_path,
        };
        delete_all_mods_from_collections(&config, &folder).unwrap();

        let col1 = block_on(get_collection(clone_config(&config), "Col1".to_string())).unwrap();
        let col2 = block_on(get_collection(clone_config(&config), "Col2".to_string())).unwrap();
        assert_eq!(col1.mods.len(), 1);
        assert_eq!(col1.mods[0].name, "Outside");
        assert!(col2.mods.is_empty());
    }

    #[test]
    fn install_uninstall_and_clear_all_mods_end_to_end() {
        let (_tmp, config) = setup_test_env();

        let vanilla = config.game_path.join("bin/x64/Cyberpunk2077.exe");
        std::fs::create_dir_all(vanilla.parent().unwrap()).unwrap();
        std::fs::write(&vanilla, "vanilla binary").unwrap();

        let mod_a_path = config.base_path.join("ModA.zip");
        let mod_b_path = config.base_path.join("ModB.zip");
        create_test_zip(
            &mod_a_path,
            &[
                ("r6/scripts/mod_a.reds", "mod a script"),
                ("archive/pc/mod/mod_a.archive", "mod a archive"),
            ],
        );
        create_test_zip(&mod_b_path, &[("red4ext/plugins/mod_b.dll", "mod b dll")]);

        let mod_a = make_mod("ModA", mod_a_path, ModFileType::Zip);
        let mod_b = make_mod("ModB", mod_b_path, ModFileType::Zip);

        // Install both mods
        install_mod_internal(&config, &mod_a).unwrap();
        install_mod_internal(&config, &mod_b).unwrap();

        assert!(config.game_path.join("r6/scripts/mod_a.reds").exists());
        assert!(config.game_path.join("archive/pc/mod/mod_a.archive").exists());
        assert!(config.game_path.join("red4ext/plugins/mod_b.dll").exists());
        assert!(is_mod_deployed(&config, &mod_a).unwrap());
        assert!(is_mod_deployed(&config, &mod_b).unwrap());

        // Uninstall ModA -> removes ModA game files and staging dir, keeps ModB & vanilla
        uninstall_mod_internal(&config, &mod_a).unwrap();
        assert!(!config.game_path.join("r6/scripts/mod_a.reds").exists());
        assert!(!config.game_path.join("archive/pc/mod/mod_a.archive").exists());
        assert!(!get_staging_dir(&config.base_path).join("ModA").exists());
        assert!(!is_mod_deployed(&config, &mod_a).unwrap());
        assert!(config.game_path.join("red4ext/plugins/mod_b.dll").exists());
        assert!(vanilla.exists());

        // Reinstall ModA and run clear_all_mods -> removes all mod files & staging, keeps vanilla
        install_mod_internal(&config, &mod_a).unwrap();
        block_on(clear_all_mods(clone_config(&config))).unwrap();

        assert!(!config.game_path.join("r6/scripts/mod_a.reds").exists());
        assert!(!config.game_path.join("red4ext/plugins/mod_b.dll").exists());
        assert!(vanilla.exists());
        assert!(deploy::get_deployed_mods(clone_config(&config))
            .unwrap()
            .is_empty());
        assert!(!get_staging_dir(&config.base_path).join("ModA").exists());
        assert!(!get_staging_dir(&config.base_path).join("ModB").exists());
    }
}