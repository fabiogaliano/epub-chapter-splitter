use std::collections::HashMap;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::archive::ArchiveReader;
use crate::error::{Result, SplitterError};
use crate::types::{EpubVersion, OpfData};

/// Parse the OPF package file and extract metadata, manifest, and spine
pub fn parse_opf(archive: &mut dyn ArchiveReader, opf_path: &str) -> Result<OpfData> {
    let content = archive.read_file_string(opf_path)?;

    let opf_dir = Path::new(opf_path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    parse_opf_content(&content, &opf_dir)
}

fn parse_opf_content(content: &str, opf_dir: &str) -> Result<OpfData> {
    let mut manifest = HashMap::new();
    let mut spine_idrefs = Vec::new();
    let mut ncx_href = None;
    let mut nav_href = None;
    let mut title = None;
    let mut author = None;
    let mut version = EpubVersion::Epub2;
    let mut in_title = false;
    let mut in_creator = false;

    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name();
                let local_name = String::from_utf8_lossy(name.as_ref());

                if local_name.ends_with("package") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"version" {
                            let ver = String::from_utf8_lossy(&attr.value);
                            if ver.starts_with("3") {
                                version = EpubVersion::Epub3;
                            }
                        }
                    }
                } else if local_name.ends_with("title") {
                    in_title = true;
                } else if local_name.ends_with("creator") {
                    in_creator = true;
                }
            }
            Ok(Event::Empty(e)) => {
                let name = e.name();
                let local_name = String::from_utf8_lossy(name.as_ref());

                if local_name.ends_with("item") {
                    let mut id = String::new();
                    let mut href = String::new();
                    let mut media_type = String::new();
                    let mut properties = String::new();

                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => id = String::from_utf8_lossy(&attr.value).to_string(),
                            b"href" => href = String::from_utf8_lossy(&attr.value).to_string(),
                            b"media-type" => {
                                media_type = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            b"properties" => {
                                properties = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            _ => {}
                        }
                    }

                    // Check for NCX
                    if media_type.contains("ncx") {
                        ncx_href = Some(href.clone());
                    }

                    // Check for EPUB 3 nav document
                    if properties.contains("nav") {
                        nav_href = Some(href.clone());
                    }

                    if !id.is_empty() {
                        manifest.insert(id, href);
                    }
                } else if local_name.ends_with("itemref") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref" {
                            spine_idrefs.push(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }
            }
            Ok(Event::Text(e)) => {
                let text = e.unescape().unwrap_or_default().to_string();
                if in_title && title.is_none() {
                    title = Some(text);
                } else if in_creator && author.is_none() {
                    author = Some(text);
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                let local_name = String::from_utf8_lossy(name.as_ref());
                if local_name.ends_with("title") {
                    in_title = false;
                } else if local_name.ends_with("creator") {
                    in_creator = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(SplitterError::Parse(e.to_string())),
            _ => {}
        }
    }

    // Resolve spine idrefs to hrefs with opf_dir prefix
    let spine: Vec<String> = spine_idrefs
        .iter()
        .filter_map(|idref| manifest.get(idref))
        .map(|href| prefix_path(opf_dir, href))
        .collect();

    // Resolve href paths with opf_dir
    let ncx_path = ncx_href.map(|h| prefix_path(opf_dir, &h));
    let nav_path = nav_href.map(|h| prefix_path(opf_dir, &h));

    Ok(OpfData {
        version,
        opf_dir: opf_dir.to_string(),
        manifest,
        spine,
        ncx_path,
        nav_path,
        title,
        author,
    })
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
    fn test_parse_epub2_opf() {
        let opf = r#"<?xml version="1.0"?>
            <package version="2.0" xmlns="http://www.idpf.org/2007/opf">
                <metadata>
                    <dc:title>Test Book</dc:title>
                    <dc:creator>Test Author</dc:creator>
                </metadata>
                <manifest>
                    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
                    <item id="ch1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
                </manifest>
                <spine toc="ncx">
                    <itemref idref="ch1"/>
                </spine>
            </package>"#;

        let result = parse_opf_content(opf, "OEBPS").unwrap();
        assert_eq!(result.version, EpubVersion::Epub2);
        assert_eq!(result.title, Some("Test Book".to_string()));
        assert_eq!(result.author, Some("Test Author".to_string()));
        assert_eq!(result.ncx_path, Some("OEBPS/toc.ncx".to_string()));
        assert_eq!(result.spine, vec!["OEBPS/chapter1.xhtml"]);
    }

    #[test]
    fn test_parse_epub3_opf() {
        let opf = r#"<?xml version="1.0"?>
            <package version="3.0" xmlns="http://www.idpf.org/2007/opf">
                <manifest>
                    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
                </manifest>
                <spine/>
            </package>"#;

        let result = parse_opf_content(opf, "").unwrap();
        assert_eq!(result.version, EpubVersion::Epub3);
        assert_eq!(result.nav_path, Some("nav.xhtml".to_string()));
    }
}
