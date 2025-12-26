use std::fs;
use std::path::Path;

use crate::archive::EpubArchive;
use crate::content::extract_chapters;
use crate::error::{Result, SplitterError};
use crate::metadata::{find_opf_path, parse_opf};
use crate::toc::TocParserRegistry;
use crate::types::{BookManifest, Chapter, TocEntry};

/// Main coordinator for splitting EPUB files into chapters
pub struct EpubSplitter {
    archive: EpubArchive,
    opf_dir: String,
    spine: Vec<String>,
    toc_entries: Vec<TocEntry>,
    book_title: Option<String>,
    book_author: Option<String>,
}

impl EpubSplitter {
    /// Create a new splitter for the given EPUB file
    pub fn new(path: &str) -> Result<Self> {
        let mut archive = EpubArchive::open(path)?;

        // Find OPF path from container.xml
        let opf_path = find_opf_path(&mut archive)?;

        // Parse OPF for manifest, spine, metadata, and version
        let opf_data = parse_opf(&mut archive, &opf_path)?;

        // Get TOC entries using the parser registry
        let registry = TocParserRegistry::new();
        let toc_entries = registry.parse(&mut archive, &opf_data)?;

        Ok(Self {
            archive,
            opf_dir: opf_data.opf_dir,
            spine: opf_data.spine,
            toc_entries,
            book_title: opf_data.title,
            book_author: opf_data.author,
        })
    }

    /// Get all chapters with their content
    pub fn get_chapters(&mut self) -> Result<Vec<Chapter>> {
        extract_chapters(
            &mut self.archive,
            &self.toc_entries,
            &self.spine,
            &self.opf_dir,
        )
    }

    /// Get book metadata (title, author)
    pub fn get_metadata(&self) -> (Option<String>, Option<String>) {
        (self.book_title.clone(), self.book_author.clone())
    }

    /// Split the EPUB and write chapters to the specified directory
    pub fn split_to_directory(&mut self, output_dir: &Path) -> Result<BookManifest> {
        let chapters = self.get_chapters()?;
        let (title, author) = self.get_metadata();

        // Create output directory
        fs::create_dir_all(output_dir)?;

        // Create chapters subdirectory
        let chapters_dir = output_dir.join("chapters");
        fs::create_dir_all(&chapters_dir)?;

        let mut chapter_infos = Vec::new();

        for chapter in &chapters {
            let chapter_path = chapters_dir.join(&chapter.info.file);
            fs::write(&chapter_path, &chapter.content)?;
            chapter_infos.push(chapter.info.clone());
        }

        let manifest = BookManifest {
            title,
            author,
            chapters: chapter_infos,
        };

        // Write manifest
        let manifest_path = output_dir.join("book.json");
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| SplitterError::Parse(e.to_string()))?;
        fs::write(manifest_path, manifest_json)?;

        Ok(manifest)
    }
}
