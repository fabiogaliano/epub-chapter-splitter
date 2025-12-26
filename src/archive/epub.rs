use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

use crate::error::{Result, SplitterError};
use super::ArchiveReader;

/// EPUB archive wrapper around ZipArchive
pub struct EpubArchive {
    archive: ZipArchive<File>,
    file_list: Vec<String>,
}

impl EpubArchive {
    pub fn open(path: &str) -> Result<Self> {
        let file = File::open(path)?;
        let archive = ZipArchive::new(file)?;

        // Cache file list for existence checks
        let file_list: Vec<String> = archive.file_names().map(|s| s.to_string()).collect();

        Ok(Self { archive, file_list })
    }
}

impl ArchiveReader for EpubArchive {
    fn file_exists(&self, path: &str) -> bool {
        self.file_list.iter().any(|f| f == path)
    }

    fn read_file(&mut self, path: &str) -> Result<Vec<u8>> {
        let mut file = self.archive.by_name(path)?;
        let mut content = Vec::new();
        file.read_to_end(&mut content)?;
        Ok(content)
    }

    fn read_file_string(&mut self, path: &str) -> Result<String> {
        let mut file = self.archive.by_name(path)?;
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        Ok(content)
    }

    fn list_files(&self) -> Vec<String> {
        self.file_list.clone()
    }
}

impl EpubArchive {
    /// Try to read file with fallback path resolution
    pub fn read_file_with_fallback(&mut self, path: &str, opf_dir: &str) -> Result<String> {
        // Try exact path first
        if let Ok(content) = self.read_file_string(path) {
            return Ok(content);
        }

        // Try without leading directory
        let stripped = path.trim_start_matches(&format!("{}/", opf_dir));
        if let Ok(content) = self.read_file_string(stripped) {
            return Ok(content);
        }

        Err(SplitterError::MissingFile(path.to_string()))
    }
}
