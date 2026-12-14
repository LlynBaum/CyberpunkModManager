use std::path::{Path, PathBuf};
use crate::extractors::ArchiveProvider;

pub struct SevenZProvider;
impl ArchiveProvider for SevenZProvider {
    fn extract(&self, archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
        let mut files: Vec<PathBuf> = vec![];
        sevenz_rust2::decompress_file_with_extract_fn(
            archive_path,
            dest_dir,
            |entry, reader, dest| {
                if !entry.is_directory() {
                    files.push(PathBuf::from(entry.name()));
                }
                sevenz_rust2::default_entry_extract_fn(entry, reader, dest)
            },
        )
            .map_err(|e| e.to_string())?;
        Ok(files)
    }
}