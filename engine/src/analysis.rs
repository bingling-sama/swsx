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
        .filter(|record| record.cache_storage_bytes as f64 / record.usage_bytes as f64 > 0.90)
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
        total_usage_bytes: parsed
            .quota_records
            .iter()
            .map(|record| record.usage_bytes)
            .sum(),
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
