use std::io::Write;
use std::path::Path;
use zip::write::SimpleFileOptions;

use crate::app_config::AppConfig;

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

pub fn create_test_zip(zip_path: &Path, entries: &[(&str, &str)]) {
    let file = std::fs::File::create(zip_path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    for (name, content) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }

    writer.finish().unwrap();
}