use crate::archive::ArchiveReader;
use crate::error::{Result, SplitterError};
use crate::types::{OpfData, TocEntry};

use super::{NavParser, NcxParser, TocParser};

/// Registry of TOC parsers with priority-based fallback
///
/// Parsers are tried in priority order (highest first).
/// The first parser that succeeds and returns non-empty entries wins.
pub struct TocParserRegistry {
    parsers: Vec<Box<dyn TocParser>>,
}

impl Default for TocParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl TocParserRegistry {
    /// Create a new registry with the standard parsers
    pub fn new() -> Self {
        let mut registry = Self {
            parsers: Vec::new(),
        };

        // Register standard parsers
        registry.register(Box::new(NavParser)); // Priority 10
        registry.register(Box::new(NcxParser)); // Priority 0

        registry
    }

    /// Register a new parser. Parsers are sorted by priority after registration.
    pub fn register(&mut self, parser: Box<dyn TocParser>) {
        self.parsers.push(parser);
        self.parsers.sort_by(|a, b| b.priority().cmp(&a.priority()));
    }

    /// Parse TOC entries using the registered parsers.
    /// Tries each parser in priority order until one succeeds with entries.
    pub fn parse(
        &self,
        archive: &mut dyn ArchiveReader,
        opf: &OpfData,
    ) -> Result<Vec<TocEntry>> {
        for parser in &self.parsers {
            if !parser.can_parse(archive, opf) {
                continue;
            }

            match parser.parse(archive, opf) {
                Ok(entries) if !entries.is_empty() => {
                    return Ok(entries);
                }
                Ok(_) => {
                    // Empty result, try next parser
                    continue;
                }
                Err(_) => {
                    // Parse error, try next parser
                    continue;
                }
            }
        }

        Err(SplitterError::NoChapters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_sorting() {
        let registry = TocParserRegistry::new();

        // NavParser (priority 10) should come before NcxParser (priority 0)
        assert_eq!(registry.parsers[0].name(), "Nav");
        assert_eq!(registry.parsers[1].name(), "NCX");
    }
}
