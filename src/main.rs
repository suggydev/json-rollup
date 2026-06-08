use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

mod merger;
mod reader;
mod schema;
mod writer;

#[derive(Parser, Debug)]
#[command(name = "json-rollup")]
#[command(about = "Merge thousands of JSON files in milliseconds")]
#[command(version)]
struct Cli {
    #[arg(help = "Directory or file paths to scan for JSON files")]
    input: Vec<PathBuf>,

    #[arg(short, long, help = "Output file path (default: stdout)")]
    out: Option<PathBuf>,

    #[arg(long, help = "Treat all inputs as arrays and concatenate them")]
    array: bool,

    #[arg(long, help = "Treat all inputs as objects and deep-merge them")]
    object: bool,

    #[arg(long, help = "Fail on any type conflict instead of coercing")]
    strict: bool,

    #[arg(long, help = "Brew some coffee while merging")]
    coffee: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.coffee {
        println!("☕ Merging JSONs is easier with coffee. Brewing...");
    }

    if cli.input.is_empty() {
        anyhow::bail!("No input provided. Give me at least one directory or file.");
    }

    // Collect all JSON files recursively.
    let files = reader::collect_json_files(&cli.input)?;
    if files.is_empty() {
        anyhow::bail!("No .json files found in the provided paths.");
    }

    // Read and parse in parallel.
    let parsed = reader::read_all(files)?;
    if parsed.is_empty() {
        anyhow::bail!("No valid JSON files to merge.");
    }

    // Determine merge strategy.
    let strategy = schema::infer_strategy(&parsed, cli.array, cli.object)?;

    // Merge.
    let merged = merger::merge(parsed, strategy, cli.strict)?;

    // Output.
    writer::write(merged, cli.out)?;

    if cli.coffee {
        println!("☕ Done. Enjoy your coffee.");
    }

    Ok(())
}
