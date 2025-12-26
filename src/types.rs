use serde::Serialize;
use std::collections::HashMap;

/// Metadata and chapter listing for an EPUB book
#[derive(Debug, Serialize, Clone)]
pub struct BookManifest {
    pub title: Option<String>,
    pub author: Option<String>,
    pub chapters: Vec<ChapterInfo>,
}

/// Information about a single chapter
#[derive(Debug, Serialize, Clone)]
pub struct ChapterInfo {
    pub index: usize,
    pub file: String,
    pub title: String,
    pub word_count: usize,
}

/// A chapter with its content
#[derive(Debug, Clone)]
pub struct Chapter {
    pub info: ChapterInfo,
    pub content: String,
}

/// An entry in the table of contents
#[derive(Debug, Clone)]
pub struct TocEntry {
    pub title: String,
    pub src: String,
}

/// EPUB version identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpubVersion {
    Epub2,
    Epub3,
}

/// Parsed data from the OPF package file
#[derive(Debug, Clone)]
pub struct OpfData {
    pub version: EpubVersion,
    pub opf_dir: String,
    pub manifest: HashMap<String, String>,
    pub spine: Vec<String>,
    pub ncx_path: Option<String>,
    pub nav_path: Option<String>,
    pub title: Option<String>,
    pub author: Option<String>,
}
