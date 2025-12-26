//! EPUB Chapter Splitter - Extract chapters from EPUB files as Markdown
//!
//! This library provides functionality to parse EPUB 2.0 and 3.0 files,
//! extract their table of contents, and convert chapters to Markdown.
//!
//! # Example
//!
//! ```no_run
//! use epub_chapter_splitter::EpubSplitter;
//! use std::path::Path;
//!
//! let mut splitter = EpubSplitter::new("book.epub").unwrap();
//! let manifest = splitter.split_to_directory(Path::new("output")).unwrap();
//!
//! println!("Title: {:?}", manifest.title);
//! println!("Chapters: {}", manifest.chapters.len());
//! ```

mod archive;
mod content;
mod error;
mod metadata;
mod splitter;
mod toc;
mod types;

// Public API
pub use error::{Result, SplitterError};
pub use splitter::EpubSplitter;
pub use types::{BookManifest, Chapter, ChapterInfo};

// Re-export for extensibility (adding custom parsers)
pub use toc::{TocParser, TocParserRegistry};
pub use types::{EpubVersion, OpfData, TocEntry};
