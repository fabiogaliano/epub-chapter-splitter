mod fallback;
mod nav;
mod ncx;

pub use fallback::TocParserRegistry;
pub use nav::NavParser;
pub use ncx::NcxParser;

use crate::archive::ArchiveReader;
use crate::error::Result;
use crate::types::{OpfData, TocEntry};

/// Trait for TOC parsers - implement this for new formats
///
/// The registry will try parsers in priority order (highest first),
/// falling back to the next parser if one fails or returns empty results.
pub trait TocParser: Send + Sync {
    /// Human-readable name for diagnostics
    fn name(&self) -> &'static str;

    /// Priority determines fallback order. Higher values are tried first.
    /// Standard priorities:
    /// - 10: Nav (EPUB 3 preferred)
    /// -  0: NCX (EPUB 2 standard)
    /// - -10: Fallback parsers (last resort)
    fn priority(&self) -> i32 {
        0
    }

    /// Check if this parser can handle the given EPUB.
    /// Called before parse() to allow parsers to self-select.
    fn can_parse(&self, archive: &dyn ArchiveReader, opf: &OpfData) -> bool;

    /// Parse and return TOC entries.
    /// Should return an empty Vec rather than error for "no entries found".
    fn parse(&self, archive: &mut dyn ArchiveReader, opf: &OpfData) -> Result<Vec<TocEntry>>;
}
