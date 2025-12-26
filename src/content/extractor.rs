use std::collections::HashMap;

use crate::archive::EpubArchive;
use crate::error::{Result, SplitterError};
use crate::types::{Chapter, ChapterInfo, TocEntry};

use super::converter::{clean_markdown, sanitize_filename};

/// Extract chapters from the EPUB archive based on TOC entries and spine order
pub fn extract_chapters(
    archive: &mut EpubArchive,
    toc_entries: &[TocEntry],
    spine: &[String],
    opf_dir: &str,
) -> Result<Vec<Chapter>> {
    if toc_entries.is_empty() {
        return Err(SplitterError::NoChapters);
    }

    // Create a mapping from file path (without anchor) to spine index
    let spine_index: HashMap<String, usize> = spine
        .iter()
        .enumerate()
        .map(|(i, path)| (path.clone(), i))
        .collect();

    let mut chapters = Vec::new();

    for (idx, toc_entry) in toc_entries.iter().enumerate() {
        // Get the file path without anchor
        let file_path = toc_entry.src.split('#').next().unwrap_or(&toc_entry.src);

        // Find where this chapter starts in the spine
        let start_idx = spine_index.get(file_path).copied();

        // Find where the next chapter starts
        let next_entry = toc_entries.get(idx + 1);
        let end_idx = next_entry.and_then(|e| {
            let next_path = e.src.split('#').next().unwrap_or(&e.src);
            spine_index.get(next_path).copied()
        });

        // Collect content from all files in this chapter's range
        let mut html_content = String::new();

        if let Some(start) = start_idx {
            let end = end_idx.unwrap_or(spine.len());
            for spine_path in &spine[start..end] {
                if let Ok(content) = archive.read_file_with_fallback(spine_path, opf_dir) {
                    html_content.push_str(&content);
                    html_content.push('\n');
                }
            }
        } else {
            // Fallback: just get the single file
            if let Ok(content) = archive.read_file_with_fallback(file_path, opf_dir) {
                html_content = content;
            }
        }

        // Convert HTML to markdown
        let markdown = html2md::parse_html(&html_content);
        let markdown = clean_markdown(&markdown);

        let word_count = markdown.split_whitespace().count();

        // Generate filename
        let safe_title = sanitize_filename(&toc_entry.title);
        let file = format!("{:02}_{}.md", idx, safe_title);

        chapters.push(Chapter {
            info: ChapterInfo {
                index: idx,
                file,
                title: toc_entry.title.clone(),
                word_count,
            },
            content: markdown,
        });
    }

    Ok(chapters)
}
