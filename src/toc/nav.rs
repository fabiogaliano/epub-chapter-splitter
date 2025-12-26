use quick_xml::events::Event;
use quick_xml::Reader;

use crate::archive::ArchiveReader;
use crate::error::{Result, SplitterError};
use crate::types::{EpubVersion, OpfData, TocEntry};

use super::TocParser;

/// EPUB 3.0 Navigation Document parser
pub struct NavParser;

impl TocParser for NavParser {
    fn name(&self) -> &'static str {
        "Nav"
    }

    fn priority(&self) -> i32 {
        10 // Higher priority - preferred for EPUB 3
    }

    fn can_parse(&self, _archive: &dyn ArchiveReader, opf: &OpfData) -> bool {
        // Only use for EPUB 3 with a nav document
        opf.version == EpubVersion::Epub3 && opf.nav_path.is_some()
    }

    fn parse(&self, archive: &mut dyn ArchiveReader, opf: &OpfData) -> Result<Vec<TocEntry>> {
        let nav_path = match &opf.nav_path {
            Some(path) => path,
            None => return Ok(Vec::new()),
        };

        let content = archive.read_file_string(nav_path)?;
        parse_nav_content(&content, &opf.opf_dir)
    }
}

fn parse_nav_content(content: &str, opf_dir: &str) -> Result<Vec<TocEntry>> {
    let mut entries = Vec::new();
    let mut in_toc_nav = false;
    let mut in_anchor = false;
    let mut current_href = String::new();
    let mut current_title = String::new();
    let mut ol_depth = 0;

    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name();
                let local_name = String::from_utf8_lossy(name.as_ref());

                if local_name == "nav" {
                    for attr in e.attributes().flatten() {
                        let key = String::from_utf8_lossy(attr.key.as_ref());
                        let val = String::from_utf8_lossy(&attr.value);
                        if key.contains("type") && val.contains("toc") {
                            in_toc_nav = true;
                        }
                    }
                } else if in_toc_nav && local_name == "ol" {
                    ol_depth += 1;
                } else if in_toc_nav && local_name == "a" {
                    in_anchor = true;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"href" {
                            current_href = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if in_anchor {
                    current_title = e.unescape().unwrap_or_default().to_string();
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                let local_name = String::from_utf8_lossy(name.as_ref());

                if local_name == "nav" {
                    in_toc_nav = false;
                } else if in_toc_nav && local_name == "ol" {
                    ol_depth -= 1;
                } else if local_name == "a" && in_anchor {
                    in_anchor = false;
                    // Only extract first-level <ol> children (chapters)
                    if !current_href.is_empty() && !current_title.is_empty() && ol_depth == 1 {
                        let full_src = prefix_path(opf_dir, &current_href);
                        entries.push(TocEntry {
                            title: current_title.clone(),
                            src: full_src,
                        });
                    }
                    current_href.clear();
                    current_title.clear();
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
    fn test_parse_nav() {
        let nav = r#"<?xml version="1.0"?>
            <html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
                <body>
                    <nav epub:type="toc">
                        <ol>
                            <li><a href="chapter1.xhtml">Chapter 1</a>
                                <ol>
                                    <li><a href="chapter1.xhtml#s1">Section 1.1</a></li>
                                </ol>
                            </li>
                            <li><a href="chapter2.xhtml">Chapter 2</a></li>
                        </ol>
                    </nav>
                </body>
            </html>"#;

        let entries = parse_nav_content(nav, "OEBPS").unwrap();

        // Should only get first-level entries
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Chapter 1");
        assert_eq!(entries[0].src, "OEBPS/chapter1.xhtml");
        assert_eq!(entries[1].title, "Chapter 2");
        assert_eq!(entries[1].src, "OEBPS/chapter2.xhtml");
    }
}
