# SW-Quota-Analyzer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a conservative end-to-end MVP that captures Edge internal-page snapshots, parses quota and Service Worker data, and prints read-only risk reports.

**Architecture:** A Bash entrypoint validates arguments and orchestrates two independent runtimes. A Node.js `playwright-core` collector writes `raw.json`; a Rust CLI reads that JSON, parses DOM snapshots with `scraper`, applies heuristic analysis rules, and renders terminal output. All browser interaction is read-only and cleanup is emitted only as guidance text.

**Tech Stack:** Bash, Node.js ESM, `playwright-core`, Rust 2021, `serde`, `serde_json`, `scraper`, `url`, `clap`, `comfy-table`, `anyhow`.

---

## File Structure

- `package.json`: Node package metadata and collector scripts.
- `collector/collect.mjs`: Playwright collector CLI.
- `bin/sw-quota-analyzer`: Bash orchestration entrypoint.
- `engine/Cargo.toml`: Rust crate metadata.
- `engine/src/main.rs`: CLI argument parsing and command orchestration.
- `engine/src/model.rs`: Raw JSON and normalized record types.
- `engine/src/units.rs`: Byte unit parsing and display formatting.
- `engine/src/origin.rs`: URL and extension origin normalization.
- `engine/src/parser.rs`: HTML snapshot parsing into normalized records.
- `engine/src/analysis.rs`: Cross-reference and risk rule evaluation.
- `engine/src/report.rs`: Terminal report rendering.
- `fixtures/raw.json`: Fixture matching collector output shape.
- `README.md`: Setup and usage instructions.

## Task 1: Rust Crate Skeleton and Fixture

**Files:**
- Create: `engine/Cargo.toml`
- Create: `engine/src/main.rs`
- Create: `engine/src/lib.rs`
- Create: `engine/src/model.rs`
- Create: `fixtures/raw.json`

- [ ] **Step 1: Create the Rust crate metadata**

Create `engine/Cargo.toml`:

```toml
[package]
name = "sw-quota-analyzer-engine"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
comfy-table = "7"
scraper = "0.23"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
url = "2"
```

- [ ] **Step 2: Create the fixture**

Create `fixtures/raw.json`:

```json
{
  "capturedAt": "2026-05-14T00:00:00.000Z",
  "browser": "edge",
  "pages": {
    "quotaInternals": {
      "url": "edge://quota-internals",
      "html": "<html><body><table id=\"quota\"><tr><th>Storage Key</th><th>Usage</th><th>CacheStorage</th></tr><tr><td>https://example.com</td><td>640 MiB</td><td>600 MiB</td></tr><tr><td>https://orphan.test</td><td>12 MiB</td><td>1 MiB</td></tr><tr><td>chrome-extension://abc123def456</td><td>42 MiB</td><td>40 MiB</td></tr><tr><td>chrome-extension://missing999</td><td>18 MiB</td><td>18 MiB</td></tr></table></body></html>"
    },
    "serviceWorkerInternals": {
      "url": "edge://serviceworker-internals",
      "html": "<html><body><div class=\"serviceworker\"><span class=\"scope\">https://example.com/app/</span><span class=\"status\">activated</span></div><div class=\"serviceworker\"><span class=\"scope\">chrome-extension://abc123def456/background.js</span><span class=\"status\">activated</span></div></body></html>"
    },
    "extensions": {
      "url": "edge://extensions",
      "html": "<html><body><extensions-item id=\"abc123def456\"><span id=\"name\">Sample Extension</span></extensions-item></body></html>"
    }
  }
}
```

- [ ] **Step 3: Define shared model types**

Create `engine/src/model.rs`:

```rust
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawSnapshot {
    pub captured_at: String,
    pub browser: String,
    pub pages: RawPages,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawPages {
    pub quota_internals: RawPage,
    pub service_worker_internals: RawPage,
    pub extensions: RawPage,
}

#[derive(Debug, Deserialize)]
pub struct RawPage {
    pub url: String,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OriginKind {
    Website,
    Extension,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedOrigin {
    pub value: String,
    pub kind: OriginKind,
    pub extension_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaRecord {
    pub storage_key: String,
    pub origin: NormalizedOrigin,
    pub usage_bytes: u64,
    pub cache_storage_bytes: u64,
    pub raw_source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceWorkerRecord {
    pub scope: String,
    pub origin: NormalizedOrigin,
    pub status: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionRecord {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Default)]
pub struct ParsedSnapshot {
    pub quota_records: Vec<QuotaRecord>,
    pub service_workers: Vec<ServiceWorkerRecord>,
    pub extensions: HashMap<String, ExtensionRecord>,
    pub warnings: Vec<String>,
}
```

- [ ] **Step 4: Wire module exports and temporary CLI**

Create `engine/src/lib.rs`:

```rust
pub mod model;
```

Create `engine/src/main.rs`:

```rust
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
```

- [ ] **Step 5: Verify the skeleton runs**

Run:

```bash
cd engine && cargo run -- --input ../fixtures/raw.json
```

Expected:

```text
Loaded edge snapshot captured at 2026-05-14T00:00:00.000Z
```

- [ ] **Step 6: Commit**

```bash
git add engine/Cargo.toml engine/src/main.rs engine/src/lib.rs engine/src/model.rs fixtures/raw.json
git commit -m "feat: add analyzer engine skeleton"
```

## Task 2: Unit and Origin Normalization

**Files:**
- Create: `engine/src/units.rs`
- Create: `engine/src/origin.rs`
- Modify: `engine/src/lib.rs`

- [ ] **Step 1: Write unit and origin tests**

Create `engine/src/units.rs`:

```rust
use anyhow::{anyhow, Result};

pub fn parse_bytes(input: &str) -> Result<u64> {
    let trimmed = input.trim();
    let mut parts = trimmed.split_whitespace();
    let number = parts
        .next()
        .ok_or_else(|| anyhow!("missing byte value"))?
        .replace(',', "");
    let unit = parts.next().unwrap_or("B");
    let value: f64 = number.parse()?;
    let multiplier = match unit {
        "B" | "byte" | "bytes" => 1_f64,
        "KB" => 1_000_f64,
        "MB" => 1_000_000_f64,
        "GB" => 1_000_000_000_f64,
        "KiB" => 1024_f64,
        "MiB" => 1024_f64.powi(2),
        "GiB" => 1024_f64.powi(3),
        _ => return Err(anyhow!("unsupported byte unit: {unit}")),
    };
    Ok((value * multiplier).round() as u64)
}

pub fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let value = bytes as f64;
    if value >= GIB {
        format!("{:.2} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.2} MiB", value / MIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_binary_units() {
        assert_eq!(parse_bytes("1 MiB").unwrap(), 1_048_576);
        assert_eq!(parse_bytes("1.5 GiB").unwrap(), 1_610_612_736);
    }

    #[test]
    fn parses_decimal_units() {
        assert_eq!(parse_bytes("2 MB").unwrap(), 2_000_000);
        assert_eq!(parse_bytes("1,024 KB").unwrap(), 1_024_000);
    }

    #[test]
    fn formats_large_values() {
        assert_eq!(format_bytes(1_048_576), "1.00 MiB");
    }
}
```

Create `engine/src/origin.rs`:

```rust
use crate::model::{NormalizedOrigin, OriginKind};
use url::Url;

pub fn normalize_origin(input: &str) -> NormalizedOrigin {
    if let Some(rest) = input.strip_prefix("chrome-extension://") {
        let id = rest.split('/').next().unwrap_or("").to_string();
        return NormalizedOrigin {
            value: format!("chrome-extension://{id}"),
            kind: OriginKind::Extension,
            extension_id: Some(id),
        };
    }

    if let Ok(url) = Url::parse(input) {
        if url.scheme() == "http" || url.scheme() == "https" {
            if let Some(host) = url.host_str() {
                let port = url.port().map(|p| format!(":{p}")).unwrap_or_default();
                return NormalizedOrigin {
                    value: format!("{}://{}{}", url.scheme(), host, port),
                    kind: OriginKind::Website,
                    extension_id: None,
                };
            }
        }
    }

    NormalizedOrigin {
        value: input.trim().to_string(),
        kind: OriginKind::Other,
        extension_id: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_website_origin() {
        let origin = normalize_origin("https://example.com/app/index.html");
        assert_eq!(origin.value, "https://example.com");
        assert_eq!(origin.kind, OriginKind::Website);
    }

    #[test]
    fn keeps_explicit_ports() {
        let origin = normalize_origin("http://localhost:8080/path");
        assert_eq!(origin.value, "http://localhost:8080");
    }

    #[test]
    fn normalizes_extension_origin() {
        let origin = normalize_origin("chrome-extension://abc123/background.js");
        assert_eq!(origin.value, "chrome-extension://abc123");
        assert_eq!(origin.extension_id.as_deref(), Some("abc123"));
    }
}
```

- [ ] **Step 2: Export modules**

Modify `engine/src/lib.rs`:

```rust
pub mod model;
pub mod origin;
pub mod units;
```

- [ ] **Step 3: Run tests**

Run:

```bash
cd engine && cargo test
```

Expected: all unit tests pass.

- [ ] **Step 4: Commit**

```bash
git add engine/src/lib.rs engine/src/origin.rs engine/src/units.rs
git commit -m "feat: add storage normalization helpers"
```

## Task 3: HTML Snapshot Parser

**Files:**
- Create: `engine/src/parser.rs`
- Modify: `engine/src/lib.rs`
- Modify: `engine/src/main.rs`

- [ ] **Step 1: Create parser with tests**

Create `engine/src/parser.rs`:

```rust
use crate::model::{
    ExtensionRecord, ParsedSnapshot, QuotaRecord, RawSnapshot, ServiceWorkerRecord,
};
use crate::origin::normalize_origin;
use crate::units::parse_bytes;
use anyhow::Result;
use scraper::{Html, Selector};

pub fn parse_snapshot(raw: &RawSnapshot) -> ParsedSnapshot {
    let mut parsed = ParsedSnapshot::default();
    parse_quota(&raw.pages.quota_internals.html, &mut parsed);
    parse_service_workers(&raw.pages.service_worker_internals.html, &mut parsed);
    parse_extensions(&raw.pages.extensions.html, &mut parsed);
    parsed
}

fn parse_quota(html: &str, parsed: &mut ParsedSnapshot) {
    let document = Html::parse_document(html);
    let row_selector = Selector::parse("tr").unwrap();
    let cell_selector = Selector::parse("td").unwrap();

    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|cell| text_of(cell.text()))
            .collect();
        if cells.len() < 3 {
            continue;
        }

        let usage = match parse_bytes(&cells[1]) {
            Ok(value) => value,
            Err(err) => {
                parsed.warnings.push(format!(
                    "Could not parse usage '{}' for '{}': {err}",
                    cells[1], cells[0]
                ));
                continue;
            }
        };
        let cache = match parse_bytes(&cells[2]) {
            Ok(value) => value,
            Err(err) => {
                parsed.warnings.push(format!(
                    "Could not parse cache usage '{}' for '{}': {err}",
                    cells[2], cells[0]
                ));
                0
            }
        };

        parsed.quota_records.push(QuotaRecord {
            storage_key: cells[0].clone(),
            origin: normalize_origin(&cells[0]),
            usage_bytes: usage,
            cache_storage_bytes: cache,
            raw_source: cells.join(" | "),
        });
    }
}

fn parse_service_workers(html: &str, parsed: &mut ParsedSnapshot) {
    let document = Html::parse_document(html);
    let worker_selector = Selector::parse(".serviceworker").unwrap();
    let scope_selector = Selector::parse(".scope").unwrap();
    let status_selector = Selector::parse(".status").unwrap();

    for worker in document.select(&worker_selector) {
        let scope = worker
            .select(&scope_selector)
            .next()
            .map(|node| text_of(node.text()));
        let status = worker
            .select(&status_selector)
            .next()
            .map(|node| text_of(node.text()));
        let Some(scope) = scope else {
            continue;
        };
        let status = status.unwrap_or_else(|| "unknown".to_string());
        let is_active = status.to_ascii_lowercase().contains("activ");
        parsed.service_workers.push(ServiceWorkerRecord {
            origin: normalize_origin(&scope),
            scope,
            status,
            is_active,
        });
    }
}

fn parse_extensions(html: &str, parsed: &mut ParsedSnapshot) {
    let document = Html::parse_document(html);
    let item_selector = Selector::parse("extensions-item").unwrap();
    let name_selector = Selector::parse("#name, .name").unwrap();

    for item in document.select(&item_selector) {
        let Some(id) = item.value().attr("id") else {
            continue;
        };
        let name = item
            .select(&name_selector)
            .next()
            .map(|node| text_of(node.text()))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| id.to_string());
        parsed.extensions.insert(
            id.to_string(),
            ExtensionRecord {
                id: id.to_string(),
                name,
            },
        );
    }
}

fn text_of<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    parts
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_raw_json(input: &str) -> Result<ParsedSnapshot> {
    let raw: RawSnapshot = serde_json::from_str(input)?;
    Ok(parse_snapshot(&raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture_records() {
        let input = include_str!("../../fixtures/raw.json");
        let parsed = parse_raw_json(input).unwrap();
        assert_eq!(parsed.quota_records.len(), 4);
        assert_eq!(parsed.service_workers.len(), 2);
        assert_eq!(parsed.extensions["abc123def456"].name, "Sample Extension");
        assert!(parsed.warnings.is_empty());
    }
}
```

- [ ] **Step 2: Export parser module**

Modify `engine/src/lib.rs`:

```rust
pub mod model;
pub mod origin;
pub mod parser;
pub mod units;
```

- [ ] **Step 3: Update CLI to parse records**

Modify `engine/src/main.rs`:

```rust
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
```

- [ ] **Step 4: Run tests and CLI**

Run:

```bash
cd engine && cargo test && cargo run -- --input ../fixtures/raw.json
```

Expected CLI output:

```text
Parsed 4 quota records, 2 service workers, 1 extensions
```

- [ ] **Step 5: Commit**

```bash
git add engine/src/lib.rs engine/src/main.rs engine/src/parser.rs
git commit -m "feat: parse browser storage snapshots"
```

## Task 4: Analysis Rules

**Files:**
- Create: `engine/src/analysis.rs`
- Modify: `engine/src/lib.rs`

- [ ] **Step 1: Create analysis module and tests**

Create `engine/src/analysis.rs`:

```rust
use crate::model::{OriginKind, ParsedSnapshot, QuotaRecord};
use std::collections::HashSet;

#[derive(Debug)]
pub struct AnalysisConfig {
    pub bloat_threshold_bytes: u64,
}

#[derive(Debug)]
pub struct AnalysisReport {
    pub total_usage_bytes: u64,
    pub top_consumers: Vec<QuotaRecord>,
    pub orphaned_storage: Vec<QuotaRecord>,
    pub bloat_risks: Vec<QuotaRecord>,
    pub extension_residue: Vec<QuotaRecord>,
}

pub fn analyze(parsed: &ParsedSnapshot, top_n: usize, config: AnalysisConfig) -> AnalysisReport {
    let active_origins: HashSet<String> = parsed
        .service_workers
        .iter()
        .filter(|worker| worker.is_active)
        .map(|worker| worker.origin.value.clone())
        .collect();

    let known_extensions: HashSet<String> = parsed.extensions.keys().cloned().collect();

    let mut top_consumers = parsed.quota_records.clone();
    top_consumers.sort_by(|left, right| right.usage_bytes.cmp(&left.usage_bytes));
    top_consumers.truncate(top_n);

    let orphaned_storage = parsed
        .quota_records
        .iter()
        .filter(|record| record.usage_bytes > 0)
        .filter(|record| !active_origins.contains(&record.origin.value))
        .cloned()
        .collect();

    let bloat_risks = parsed
        .quota_records
        .iter()
        .filter(|record| record.usage_bytes >= config.bloat_threshold_bytes)
        .filter(|record| record.usage_bytes > 0)
        .filter(|record| {
            record.cache_storage_bytes as f64 / record.usage_bytes as f64 > 0.90
        })
        .cloned()
        .collect();

    let extension_residue = parsed
        .quota_records
        .iter()
        .filter(|record| record.origin.kind == OriginKind::Extension)
        .filter(|record| {
            record
                .origin
                .extension_id
                .as_ref()
                .is_some_and(|id| !known_extensions.contains(id))
        })
        .cloned()
        .collect();

    AnalysisReport {
        total_usage_bytes: parsed.quota_records.iter().map(|record| record.usage_bytes).sum(),
        top_consumers,
        orphaned_storage,
        bloat_risks,
        extension_residue,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_raw_json;

    #[test]
    fn detects_expected_fixture_risks() {
        let parsed = parse_raw_json(include_str!("../../fixtures/raw.json")).unwrap();
        let report = analyze(
            &parsed,
            10,
            AnalysisConfig {
                bloat_threshold_bytes: 500 * 1024 * 1024,
            },
        );

        assert_eq!(report.top_consumers[0].origin.value, "https://example.com");
        assert!(report
            .orphaned_storage
            .iter()
            .any(|record| record.origin.value == "https://orphan.test"));
        assert!(report
            .bloat_risks
            .iter()
            .any(|record| record.origin.value == "https://example.com"));
        assert!(report
            .extension_residue
            .iter()
            .any(|record| record.origin.value == "chrome-extension://missing999"));
    }
}
```

- [ ] **Step 2: Export analysis module**

Modify `engine/src/lib.rs`:

```rust
pub mod analysis;
pub mod model;
pub mod origin;
pub mod parser;
pub mod units;
```

- [ ] **Step 3: Run tests**

Run:

```bash
cd engine && cargo test
```

Expected: all tests pass.

- [ ] **Step 4: Commit**

```bash
git add engine/src/lib.rs engine/src/analysis.rs
git commit -m "feat: detect storage risk candidates"
```

## Task 5: Report Renderer and Engine CLI

**Files:**
- Create: `engine/src/report.rs`
- Modify: `engine/src/lib.rs`
- Modify: `engine/src/main.rs`

- [ ] **Step 1: Create report renderer**

Create `engine/src/report.rs`:

```rust
use crate::analysis::AnalysisReport;
use crate::model::{ParsedSnapshot, QuotaRecord};
use crate::units::format_bytes;
use comfy_table::{presets::UTF8_FULL, Cell, Table};

pub fn render_report(parsed: &ParsedSnapshot, report: &AnalysisReport) -> String {
    let mut output = String::new();
    output.push_str("SW-Quota-Analyzer Report\n");
    output.push_str("========================\n\n");
    output.push_str(&format!(
        "Parsed: {} quota records, {} service workers, {} extensions\n",
        parsed.quota_records.len(),
        parsed.service_workers.len(),
        parsed.extensions.len()
    ));
    output.push_str(&format!(
        "Total usage: {}\n\n",
        format_bytes(report.total_usage_bytes)
    ));

    output.push_str("Top Storage Consumers\n");
    output.push_str(&quota_table(&report.top_consumers));
    output.push('\n');

    output.push_str("Orphaned Storage Candidates\n");
    output.push_str(&quota_table(&report.orphaned_storage));
    output.push('\n');

    output.push_str("Cache Bloat Risk Candidates\n");
    output.push_str(&quota_table(&report.bloat_risks));
    output.push('\n');

    output.push_str("Extension Residue Candidates\n");
    output.push_str(&quota_table(&report.extension_residue));
    output.push('\n');

    output.push_str("Cleanup Guidance\n");
    for record in report
        .orphaned_storage
        .iter()
        .chain(report.bloat_risks.iter())
        .chain(report.extension_residue.iter())
    {
        output.push_str(&format!(
            "- Inspect and clear site data for {} from Edge settings. CDP reference only: Storage.clearDataForOrigin(origin: \"{}\", storageTypes: \"all\")\n",
            record.origin.value, record.origin.value
        ));
    }
    if report.orphaned_storage.is_empty()
        && report.bloat_risks.is_empty()
        && report.extension_residue.is_empty()
    {
        output.push_str("- No cleanup candidates found by MVP heuristics.\n");
    }

    if !parsed.warnings.is_empty() {
        output.push_str("\nParser Warnings\n");
        for warning in &parsed.warnings {
            output.push_str(&format!("- {warning}\n"));
        }
    }

    output
}

fn quota_table(records: &[QuotaRecord]) -> String {
    if records.is_empty() {
        return "No candidates.\n".to_string();
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec![
        Cell::new("Origin"),
        Cell::new("Usage"),
        Cell::new("CacheStorage"),
        Cell::new("Kind"),
    ]);

    for record in records {
        table.add_row(vec![
            Cell::new(&record.origin.value),
            Cell::new(format_bytes(record.usage_bytes)),
            Cell::new(format_bytes(record.cache_storage_bytes)),
            Cell::new(format!("{:?}", record.origin.kind)),
        ]);
    }

    format!("{table}\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{analyze, AnalysisConfig};
    use crate::parser::parse_raw_json;

    #[test]
    fn renders_expected_sections() {
        let parsed = parse_raw_json(include_str!("../../fixtures/raw.json")).unwrap();
        let report = analyze(
            &parsed,
            10,
            AnalysisConfig {
                bloat_threshold_bytes: 500 * 1024 * 1024,
            },
        );
        let output = render_report(&parsed, &report);
        assert!(output.contains("Top Storage Consumers"));
        assert!(output.contains("Orphaned Storage Candidates"));
        assert!(output.contains("Cache Bloat Risk Candidates"));
        assert!(output.contains("Extension Residue Candidates"));
        assert!(output.contains("Storage.clearDataForOrigin"));
    }
}
```

- [ ] **Step 2: Export report module**

Modify `engine/src/lib.rs`:

```rust
pub mod analysis;
pub mod model;
pub mod origin;
pub mod parser;
pub mod report;
pub mod units;
```

- [ ] **Step 3: Replace CLI with full engine command**

Modify `engine/src/main.rs`:

```rust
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
```

- [ ] **Step 4: Verify report output**

Run:

```bash
cd engine && cargo test && cargo run -- --input ../fixtures/raw.json --top 3 --threshold "500 MiB"
```

Expected output contains:

```text
SW-Quota-Analyzer Report
Top Storage Consumers
https://example.com
Cache Bloat Risk Candidates
chrome-extension://missing999
```

- [ ] **Step 5: Commit**

```bash
git add engine/src/lib.rs engine/src/main.rs engine/src/report.rs
git commit -m "feat: render storage analysis report"
```

## Task 6: Node Playwright Collector

**Files:**
- Create: `package.json`
- Create: `collector/collect.mjs`

- [ ] **Step 1: Create Node package metadata**

Create `package.json`:

```json
{
  "name": "sw-quota-analyzer",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "scripts": {
    "collect": "node collector/collect.mjs"
  },
  "dependencies": {
    "playwright-core": "^1.58.2"
  }
}
```

- [ ] **Step 2: Create collector CLI**

Create `collector/collect.mjs`:

```javascript
import { chromium } from 'playwright-core';
import { mkdir, writeFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import path from 'node:path';

const args = parseArgs(process.argv.slice(2));

if (args.help) {
  printHelp();
  process.exit(0);
}

if (!args.profile) {
  console.error('Missing required --profile <path>');
  process.exit(2);
}

const outDir = args.out ?? 'out';
const outputPath = path.join(outDir, 'raw.json');
const executablePath = args.edgePath ?? process.env.EDGE_PATH ?? findEdgeExecutable();

if (!existsSync(args.profile)) {
  console.error(`Profile path does not exist: ${args.profile}`);
  process.exit(2);
}

if (!executablePath || !existsSync(executablePath)) {
  console.error('Could not find Microsoft Edge executable. Set EDGE_PATH or pass --edge-path.');
  process.exit(2);
}

if (args.dryRun) {
  console.log(`Dry run OK: profile=${args.profile}`);
  console.log(`Dry run OK: edge=${executablePath}`);
  console.log(`Dry run OK: out=${outputPath}`);
  process.exit(0);
}

await mkdir(outDir, { recursive: true });

const context = await chromium.launchPersistentContext(args.profile, {
  executablePath,
  headless: false,
  ignoreDefaultArgs: ['--disable-extensions']
});

try {
  const pages = {
    quotaInternals: await capturePage(context, 'edge://quota-internals'),
    serviceWorkerInternals: await capturePage(context, 'edge://serviceworker-internals'),
    extensions: await capturePage(context, 'edge://extensions')
  };

  const payload = {
    capturedAt: new Date().toISOString(),
    browser: 'edge',
    pages
  };

  await writeFile(outputPath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8');
  console.log(`Wrote ${outputPath}`);
} finally {
  await context.close();
}

async function capturePage(context, url) {
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  await page.waitForFunction(
    () => document.body && document.body.innerText.trim().length > 0,
    null,
    { timeout: 10_000 }
  ).catch(() => undefined);

  const structured = await page.evaluate(() => {
    const keys = Object.keys(window).filter((key) => /quota|service|extension/i.test(key));
    return { windowKeys: keys };
  }).catch((error) => ({ error: String(error) }));

  const html = await page.content();
  await page.close();
  return { url, html, structured };
}

function parseArgs(values) {
  const result = {};
  for (let index = 0; index < values.length; index += 1) {
    const value = values[index];
    if (value === '--help') result.help = true;
    else if (value === '--profile') result.profile = values[++index];
    else if (value === '--out') result.out = values[++index];
    else if (value === '--edge-path') result.edgePath = values[++index];
    else if (value === '--dry-run') result.dryRun = true;
    else {
      console.error(`Unknown argument: ${value}`);
      process.exit(2);
    }
  }
  return result;
}

function findEdgeExecutable() {
  const candidates = [
    '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
    '/Applications/Microsoft Edge Beta.app/Contents/MacOS/Microsoft Edge Beta',
    '/Applications/Microsoft Edge Dev.app/Contents/MacOS/Microsoft Edge Dev',
    'C:\\\\Program Files (x86)\\\\Microsoft\\\\Edge\\\\Application\\\\msedge.exe',
    'C:\\\\Program Files\\\\Microsoft\\\\Edge\\\\Application\\\\msedge.exe'
  ];
  return candidates.find((candidate) => existsSync(candidate));
}

function printHelp() {
  console.log(`Usage: node collector/collect.mjs --profile <path> [--out out] [--edge-path path] [--dry-run]`);
}
```

- [ ] **Step 3: Verify argument handling without launching Edge**

Run:

```bash
npm install
node collector/collect.mjs --help
```

Expected output contains:

```text
Usage: node collector/collect.mjs --profile <path>
```

- [ ] **Step 4: Commit**

```bash
git add package.json package-lock.json collector/collect.mjs
git commit -m "feat: add read-only edge snapshot collector"
```

## Task 7: Bash Driver

**Files:**
- Create: `bin/sw-quota-analyzer`
- Modify: `README.md`

- [ ] **Step 1: Create Bash entrypoint**

Create `bin/sw-quota-analyzer`:

```bash
#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE=""
OUT_DIR="$ROOT_DIR/out"
TOP="10"
THRESHOLD="500 MiB"
SKIP_COLLECT="0"
DRY_RUN="0"

usage() {
  cat <<'USAGE'
Usage: bin/sw-quota-analyzer --profile <path> [options]

Options:
  --profile <path>      Edge User Data directory for collection
  --out <dir>           Output directory, default ./out
  --top <n>             Number of top consumers, default 10
  --threshold <value>   Bloat threshold, default "500 MiB"
  --skip-collect        Analyze an existing raw.json
  --dry-run             Validate collector launch arguments only
  --help                Show this help
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --profile) PROFILE="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    --top) TOP="$2"; shift 2 ;;
    --threshold) THRESHOLD="$2"; shift 2 ;;
    --skip-collect) SKIP_COLLECT="1"; shift ;;
    --dry-run) DRY_RUN="1"; shift ;;
    --help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage; exit 2 ;;
  esac
done

if [[ "$SKIP_COLLECT" != "1" && -z "$PROFILE" ]]; then
  echo "Missing required --profile <path>" >&2
  exit 2
fi

mkdir -p "$OUT_DIR"

if [[ "$SKIP_COLLECT" != "1" ]]; then
  if pgrep -if "Microsoft Edge|msedge" >/dev/null 2>&1; then
    echo "Microsoft Edge appears to be running. Close Edge before analyzing this profile." >&2
    exit 3
  fi

  COLLECT_ARGS=(--profile "$PROFILE" --out "$OUT_DIR")
  if [[ "$DRY_RUN" == "1" ]]; then
    COLLECT_ARGS+=(--dry-run)
  fi
  node "$ROOT_DIR/collector/collect.mjs" "${COLLECT_ARGS[@]}"
fi

if [[ "$DRY_RUN" == "1" ]]; then
  exit 0
fi

cargo run --manifest-path "$ROOT_DIR/engine/Cargo.toml" -- \
  --input "$OUT_DIR/raw.json" \
  --top "$TOP" \
  --threshold "$THRESHOLD"
```

- [ ] **Step 2: Make the entrypoint executable**

Run:

```bash
chmod +x bin/sw-quota-analyzer
```

- [ ] **Step 3: Create README**

Create `README.md`:

```markdown
# SW-Quota-Analyzer

Read-only MVP for analyzing Microsoft Edge storage quota and Service Worker
snapshots.

## Setup

```bash
npm install
cd engine && cargo test
```

## Offline Analysis

```bash
mkdir -p out
cp fixtures/raw.json out/raw.json
bin/sw-quota-analyzer --skip-collect --out out
```

## Real Collection

Close Microsoft Edge before collecting, then pass the Edge User Data directory:

```bash
bin/sw-quota-analyzer --profile "$HOME/Library/Application Support/Microsoft Edge" --out out
```

The MVP does not clear browser data, kill browser processes, or run destructive
Chrome DevTools Protocol commands. Cleanup output is guidance only.
```

- [ ] **Step 4: Verify offline driver**

Run:

```bash
mkdir -p out
cp fixtures/raw.json out/raw.json
bin/sw-quota-analyzer --skip-collect --out out --top 3
```

Expected output contains:

```text
SW-Quota-Analyzer Report
Top Storage Consumers
Cleanup Guidance
```

- [ ] **Step 5: Commit**

```bash
git add README.md bin/sw-quota-analyzer
git commit -m "feat: add analyzer driver cli"
```

## Task 8: Final Verification

**Files:**
- Modify only if verification exposes a defect in previously created files.

- [ ] **Step 1: Run Rust tests**

Run:

```bash
cd engine && cargo test
```

Expected: all tests pass.

- [ ] **Step 2: Run collector help**

Run:

```bash
node collector/collect.mjs --help
```

Expected output contains:

```text
Usage: node collector/collect.mjs --profile <path>
```

- [ ] **Step 3: Run offline end-to-end report**

Run:

```bash
mkdir -p out
cp fixtures/raw.json out/raw.json
bin/sw-quota-analyzer --skip-collect --out out --top 3 --threshold "500 MiB"
```

Expected output contains:

```text
SW-Quota-Analyzer Report
https://example.com
chrome-extension://missing999
Storage.clearDataForOrigin
```

- [ ] **Step 4: Confirm no destructive browser operations exist**

Run:

```bash
rg -n "clearDataForOrigin|rm -rf|kill|pkill|force" .
```

Expected: `clearDataForOrigin` appears only in report guidance, README, or tests; no destructive command path is present.

- [ ] **Step 5: Commit verification fixes if needed**

If verification changes Rust files, run:

```bash
git add engine/src engine/Cargo.toml Cargo.lock
git commit -m "fix: stabilize analyzer mvp verification"
```

If verification changes Node, Bash, fixture, or docs files, run:

```bash
git add package.json package-lock.json collector/collect.mjs bin/sw-quota-analyzer fixtures/raw.json README.md
git commit -m "fix: stabilize analyzer mvp verification"
```

If no files changed, do not create a commit.
