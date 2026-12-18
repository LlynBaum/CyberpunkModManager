use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

use crate::app_config::AppConfig;
use crate::extractors::ModFileType;
use crate::mods_library::Mod;

pub fn setup_test_env() -> (tempfile::TempDir, AppConfig) {
    let temp = tempfile::tempdir().unwrap();
    let config = AppConfig {
        base_path: temp.path().join("mods"),
        game_path: temp.path().join("game"),
    };

    std::fs::create_dir_all(&config.base_path).unwrap();
    std::fs::create_dir_all(&config.game_path).unwrap();
    (temp, config)
}

pub fn clone_config(config: &AppConfig) -> AppConfig {
    AppConfig {
        base_path: config.base_path.clone(),
        game_path: config.game_path.clone(),
    }
}

pub fn make_mod(name: &str, path: PathBuf, file_type: ModFileType) -> Mod {
    Mod {
        name: name.to_string(),
        path,
        file_type,
    }
}

pub fn create_test_zip(zip_path: &Path, entries: &[(&str, &str)]) {
    if let Some(parent) = zip_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let file = std::fs::File::create(zip_path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    for (name, content) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }

    writer.finish().unwrap();
}

pub fn create_test_7z(archive_path: &Path, entries: &[(&str, &str)]) {
    if let Some(parent) = archive_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let src_dir = tempfile::tempdir().unwrap();
    for (rel_path, content) in entries {
        let full = src_dir.path().join(rel_path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&full, content.as_bytes()).unwrap();
    }
    sevenz_rust2::compress_to_path(src_dir.path(), archive_path).unwrap();
}
