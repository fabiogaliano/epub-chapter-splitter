use thiserror::Error;

#[derive(Error, Debug)]
pub enum SplitterError {
    #[error("Failed to parse EPUB: {0}")]
    Parse(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("No chapters found in EPUB")]
    NoChapters,

    #[error("Missing required file: {0}")]
    MissingFile(String),
}

pub type Result<T> = std::result::Result<T, SplitterError>;
