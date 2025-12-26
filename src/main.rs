use clap::Parser;
use epub_chapter_splitter::EpubSplitter;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "epub-chapter-splitter")]
#[command(about = "Split EPUB files into individual chapter markdown files")]
#[command(version)]
struct Args {
    /// Path to the EPUB file
    #[arg()]
    epub_path: PathBuf,

    /// Output directory (default: <epub_name>_chapters)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Print chapter list without extracting
    #[arg(short, long)]
    list: bool,

    /// Output as JSON (for programmatic use)
    #[arg(long)]
    json: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let epub_path = args.epub_path.to_string_lossy().to_string();
    let mut splitter = EpubSplitter::new(&epub_path)?;

    if args.list {
        let chapters = splitter.get_chapters()?;

        if args.json {
            let infos: Vec<_> = chapters.iter().map(|c| &c.info).collect();
            println!("{}", serde_json::to_string_pretty(&infos)?);
        } else {
            println!("Chapters found: {}\n", chapters.len());
            for chapter in &chapters {
                println!(
                    "  {:2}. {} ({} words)",
                    chapter.info.index, chapter.info.title, chapter.info.word_count
                );
            }
        }
        return Ok(());
    }

    // Determine output directory
    let output_dir = args.output.unwrap_or_else(|| {
        let stem = args
            .epub_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        PathBuf::from(format!("{}_chapters", stem))
    });

    let manifest = splitter.split_to_directory(&output_dir)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&manifest)?);
    } else {
        println!("Extracted {} chapters to: {}", manifest.chapters.len(), output_dir.display());
        println!("\nManifest: {}/book.json", output_dir.display());
        println!("Chapters: {}/chapters/", output_dir.display());
    }

    Ok(())
}
