use regex::Regex;

/// Sanitize a string for use as a filename
pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
            ' ' => '_',
            _ => '_',
        })
        .collect::<String>()
        .to_lowercase()
        .chars()
        .take(50)
        .collect()
}

/// Clean up markdown output by removing excessive whitespace
pub fn clean_markdown(md: &str) -> String {
    // Collapse 3+ consecutive newlines to 2
    let re = Regex::new(r"\n{3,}").unwrap();
    let cleaned = re.replace_all(md, "\n\n");

    // Trim trailing whitespace from each line
    cleaned
        .lines()
        .map(|line| line.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(
            sanitize_filename("Chapter 1: The Beginning"),
            "chapter_1__the_beginning"
        );
        assert_eq!(sanitize_filename("Hello/World"), "hello_world");
        assert_eq!(sanitize_filename("Test!@#$%"), "test_____");
    }

    #[test]
    fn test_sanitize_filename_max_length() {
        let long_name = "a".repeat(100);
        assert_eq!(sanitize_filename(&long_name).len(), 50);
    }

    #[test]
    fn test_clean_markdown() {
        let input = "Line 1\n\n\n\nLine 2\n\n\nLine 3";
        let expected = "Line 1\n\nLine 2\n\nLine 3";
        assert_eq!(clean_markdown(input), expected);
    }

    #[test]
    fn test_clean_markdown_trailing_spaces() {
        let input = "Line 1   \nLine 2  \n";
        let expected = "Line 1\nLine 2";
        assert_eq!(clean_markdown(input), expected);
    }
}
