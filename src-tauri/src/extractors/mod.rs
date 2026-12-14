pub mod zip_archive;
pub mod rar_archive;
mod sevenz_archive;

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::mods_library::Mod;

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ModFileType {
    Zip,
    Rar,
    #[serde(rename = "7z")] SevenZ,
    Unknown(String),
}

pub trait ArchiveProvider {
    fn extract(&self, archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String>;
}

pub fn get_archive_provider(mod_file: &Mod) -> Result<Box<dyn ArchiveProvider>, String> {
    match &mod_file.file_type {
        ModFileType::Zip => Ok(Box::new(zip_archive::ZipProvider)),
        ModFileType::Rar => Ok(Box::new(rar_archive::RarProvider)),
        ModFileType::SevenZ => Ok(Box::new(sevenz_archive::SevenZProvider)),
        ModFileType::Unknown(ext) => Err(format!("Unsupported archive type: {ext}")),
    }
}