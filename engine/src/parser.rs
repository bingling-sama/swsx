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
