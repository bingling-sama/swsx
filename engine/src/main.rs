use anyhow::Result;
use clap::Parser;
use std::fs;
use sw_quota_analyzer_engine::model::RawSnapshot;
use sw_quota_analyzer_engine::parser::parse_snapshot;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = "../fixtures/raw.json")]
    input: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let raw = fs::read_to_string(args.input)?;
    let snapshot: RawSnapshot = serde_json::from_str(&raw)?;
    let parsed = parse_snapshot(&snapshot);
    println!(
        "Parsed {} quota records, {} service workers, {} extensions",
        parsed.quota_records.len(),
        parsed.service_workers.len(),
        parsed.extensions.len()
    );
    Ok(())
}
