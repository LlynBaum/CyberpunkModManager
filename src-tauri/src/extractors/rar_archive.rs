use std::path::{Path, PathBuf};
use crate::extractors::ArchiveProvider;

pub struct RarProvider;
impl ArchiveProvider for RarProvider {
    fn extract(&self, archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
        let mut archive = unrar::Archive::new(archive_path).open_for_processing().map_err(|e| e.to_string())?;

        let mut files: Vec<PathBuf> = vec![];
        while let Some(header) = archive.read_header().map_err(|e| e.to_string())? {
            if !header.entry().is_file() {
                archive = header.skip().map_err(|e| e.to_string())?;
                continue;
            }

            files.push(header.entry().filename.clone());
            archive = header.extract_with_base(&dest_dir).map_err(|e| e.to_string())?;
        }

        Ok(files)
    }
}