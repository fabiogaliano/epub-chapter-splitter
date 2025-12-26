use quick_xml::events::Event;
use quick_xml::Reader;

use crate::archive::ArchiveReader;
use crate::error::{Result, SplitterError};
use crate::types::{OpfData, TocEntry};

use super::TocParser;

/// EPUB 2.0 NCX (Navigation Control file for XML) parser
pub struct NcxParser;

impl TocParser for NcxParser {
    fn name(&self) -> &'static str {
        "NCX"
    }

    fn priority(&self) -> i32 {
        0 // Standard priority
    }

    fn can_parse(&self, _archive: &dyn ArchiveReader, opf: &OpfData) -> bool {
        opf.ncx_path.is_some()
    }

    fn parse(&self, archive: &mut dyn ArchiveReader, opf: &OpfData) -> Result<Vec<TocEntry>> {
        let ncx_path = match &opf.ncx_path {
            Some(path) => path,
            None => return Ok(Vec::new()),
        };

        let content = archive.read_file_string(ncx_path)?;
        parse_ncx_content(&content, &opf.opf_dir)
    }
}

fn parse_ncx_content(content: &str, opf_dir: &str) -> Result<Vec<TocEntry>> {
    let mut entries = Vec::new();
    let mut current_title = String::new();
    let mut in_text = false;
    let mut navpoint_depth = 0;

    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name();
                if name.as_ref() == b"navPoint" {
                    navpoint_depth += 1;
                } else if name.as_ref() == b"text" {
                    in_text = true;
                }
            }
            Ok(Event::Empty(e)) => {
                if e.name().as_ref() == b"content" {
                    // Only extract first-level navPoints (chapters)
                    if navpoint_depth == 1 {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"src" {
                                let src = String::from_utf8_lossy(&attr.value).to_string();
                                let full_src = prefix_path(opf_dir, &src);

                                if !current_title.is_empty() {
                                    entries.push(TocEntry {
                                        title: current_title.clone(),
                                        src: full_src,
                                    });
                                }
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if in_text {
                    current_title = e.unescape().unwrap_or_default().to_string();
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                if name.as_ref() == b"navPoint" {
                    navpoint_depth -= 1;
                } else if name.as_ref() == b"text" {
                    in_text = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(SplitterError::Parse(e.to_string())),
            _ => {}
        }
    }

    Ok(entries)
}

fn prefix_path(dir: &str, path: &str) -> String {
    if dir.is_empty() {
        path.to_string()
    } else {
        format!("{}/{}", dir, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ncx() {
        let ncx = r#"<?xml version="1.0"?>
            <ncx xmlns="http://www.daisy.org/z3986/2005/ncx/">
                <navMap>
                    <navPoint id="ch1">
                        <navLabel>
                            <text>Chapter 1</text>
                        </navLabel>
                        <content src="chapter1.xhtml"/>
                        <navPoint id="sub1">
                            <navLabel>
                                <text>Section 1.1</text>
                            </navLabel>
                            <content src="chapter1.xhtml#s1"/>
                        </navPoint>
                    </navPoint>
                    <navPoint id="ch2">
                        <navLabel>
                            <text>Chapter 2</text>
                        </navLabel>
                        <content src="chapter2.xhtml"/>
                    </navPoint>
                </navMap>
            </ncx>"#;

        let entries = parse_ncx_content(ncx, "OEBPS").unwrap();

        // Should only get first-level navPoints
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Chapter 1");
        assert_eq!(entries[0].src, "OEBPS/chapter1.xhtml");
        assert_eq!(entries[1].title, "Chapter 2");
        assert_eq!(entries[1].src, "OEBPS/chapter2.xhtml");
    }
}
