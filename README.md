# epub-chapter-splitter

CLI tool to split EPUB files into individual chapter markdown files.

## Installation

```bash
cargo build --release
```

Binary will be at `target/release/epub-chapter-splitter`.

## Usage

```bash
# Extract chapters to markdown files
epub-chapter-splitter book.epub

# Specify output directory
epub-chapter-splitter book.epub -o output_dir

# List chapters without extracting
epub-chapter-splitter book.epub --list

# Output as JSON
epub-chapter-splitter book.epub --json
```

## Output Structure

```
<book>_chapters/
  book.json        # Manifest with chapter metadata
  chapters/
    01_chapter.md
    02_chapter.md
    ...
```

## License

MIT
