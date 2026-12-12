use std::fs::create_dir_all;
use std::path::{Path, PathBuf};
use crate::extractors::ArchiveProvider;

pub struct ZipProvider;
impl ArchiveProvider for ZipProvider {
    fn extract(&self, archive_path: &Path, dest_dir: &Path) -> Result<Vec<PathBuf>, String> {
        let zip_file = std::fs::File::open(archive_path).map_err(|e| e.to_string())?;
        let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| e.to_string())?;

        let mut files: Vec<PathBuf> = vec![];
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
            if entry.is_dir() {
                continue;
            }

            if let Some(path) = entry.enclosed_name() {
                let out_path = dest_dir.join(&path);

                if let Some(parent_dir) = out_path.parent() {
                    create_dir_all(parent_dir).map_err(|e| e.to_string())?;
                }

                let mut out_file = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
                files.push(path);
            }
        }

        Ok(files)
    }
}