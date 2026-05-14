use anyhow::Result;
use clap::Parser;
use std::fs;
use sw_quota_analyzer_engine::analysis::{analyze, AnalysisConfig};
use sw_quota_analyzer_engine::model::RawSnapshot;
use sw_quota_analyzer_engine::parser::parse_snapshot;
use sw_quota_analyzer_engine::report::render_report;
use sw_quota_analyzer_engine::units::parse_bytes;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = "../fixtures/raw.json")]
    input: String,

    #[arg(long, default_value_t = 10)]
    top: usize,

    #[arg(long, default_value = "500 MiB")]
    threshold: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let raw = fs::read_to_string(args.input)?;
    let snapshot: RawSnapshot = serde_json::from_str(&raw)?;
    let parsed = parse_snapshot(&snapshot);
    let threshold = parse_bytes(&args.threshold)?;
    let report = analyze(
        &parsed,
        args.top,
        AnalysisConfig {
            bloat_threshold_bytes: threshold,
        },
    );
    print!("{}", render_report(&parsed, &report));
    Ok(())
}
