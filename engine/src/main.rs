use anyhow::Result;
use clap::Parser;
use std::fs;
use sw_quota_analyzer_engine::model::RawSnapshot;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = "../fixtures/raw.json")]
    input: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let raw = fs::read_to_string(args.input)?;
    let snapshot: RawSnapshot = serde_json::from_str(&raw)?;
    println!(
        "Loaded {} snapshot captured at {}",
        snapshot.browser, snapshot.captured_at
    );
    Ok(())
}
