use quick_xml::events::Event;
use quick_xml::Reader;

use crate::archive::ArchiveReader;
use crate::error::{Result, SplitterError};

const CONTAINER_PATH: &str = "META-INF/container.xml";

/// Find the OPF file path from container.xml
pub fn find_opf_path(archive: &mut dyn ArchiveReader) -> Result<String> {
    let content = archive.read_file_string(CONTAINER_PATH)?;
    parse_container_xml(&content)
}

fn parse_container_xml(content: &str) -> Result<String> {
    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if e.name().as_ref() == b"rootfile" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"full-path" {
                            return Ok(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(SplitterError::Parse(e.to_string())),
            _ => {}
        }
    }

    Err(SplitterError::Parse("OPF path not found in container.xml".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_container_xml() {
        let xml = r#"<?xml version="1.0"?>
            <container xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
                <rootfiles>
                    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
                </rootfiles>
            </container>"#;

        let result = parse_container_xml(xml).unwrap();
        assert_eq!(result, "OEBPS/content.opf");
    }
}
