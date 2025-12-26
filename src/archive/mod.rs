mod epub;

pub use epub::EpubArchive;

use crate::error::Result;

/// Abstraction over archive reading for testability and future extensibility
pub trait ArchiveReader {
    /// Check if a file exists in the archive
    fn file_exists(&self, path: &str) -> bool;

    /// Read file contents as bytes
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>>;

    /// Read file contents as UTF-8 string
    fn read_file_string(&mut self, path: &str) -> Result<String>;

    /// List all files in the archive
    fn list_files(&self) -> Vec<String>;
}
