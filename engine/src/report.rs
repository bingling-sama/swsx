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
