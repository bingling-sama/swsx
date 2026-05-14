use crate::model::{
    ExtensionRecord, ParsedSnapshot, QuotaRecord, RawSnapshot, ServiceWorkerRecord,
};
use crate::origin::normalize_origin;
use crate::units::parse_bytes;
use anyhow::Result;
use scraper::{ElementRef, Html, Selector};

pub fn parse_snapshot(raw: &RawSnapshot) -> ParsedSnapshot {
    let mut parsed = ParsedSnapshot::default();
    parse_quota(&raw.pages.quota_internals.html, &mut parsed);
    parse_service_workers(&raw.pages.service_worker_internals.html, &mut parsed);
    parse_extensions(&raw.pages.extensions, &mut parsed);
    parsed
}

fn parse_quota(html: &str, parsed: &mut ParsedSnapshot) {
    let document = Html::parse_document(html);
    let current_row_selector = Selector::parse("tr.usage-and-quota-template-row").unwrap();
    let current_rows: Vec<_> = document.select(&current_row_selector).collect();
    if !current_rows.is_empty() {
        for row in current_rows {
            parse_current_quota_row(row, parsed);
        }
        return;
    }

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

fn parse_current_quota_row(row: ElementRef<'_>, parsed: &mut ParsedSnapshot) {
    let storage_key_selector = Selector::parse(".storage-key").unwrap();
    let usage_selector = Selector::parse(".usage").unwrap();
    let cache_selector = Selector::parse(".cache-storage, .cache-storage-usage").unwrap();

    let Some(storage_key) = first_text(row, &storage_key_selector) else {
        return;
    };
    let Some(usage_text) = first_text(row, &usage_selector) else {
        return;
    };

    let usage = match parse_bytes(&usage_text) {
        Ok(value) => value,
        Err(err) => {
            parsed.warnings.push(format!(
                "Could not parse usage '{}' for '{}': {err}",
                usage_text, storage_key
            ));
            return;
        }
    };
    let cache = first_text(row, &cache_selector)
        .map(|cache_text| {
            parse_bytes(&cache_text).unwrap_or_else(|err| {
                parsed.warnings.push(format!(
                    "Could not parse cache usage '{}' for '{}': {err}",
                    cache_text, storage_key
                ));
                0
            })
        })
        .unwrap_or(0);

    parsed.quota_records.push(QuotaRecord {
        storage_key: storage_key.clone(),
        origin: normalize_origin(&storage_key),
        usage_bytes: usage,
        cache_storage_bytes: cache,
        raw_source: format!("{storage_key} | {usage_text}"),
    });
}

fn parse_service_workers(html: &str, parsed: &mut ParsedSnapshot) {
    let document = Html::parse_document(html);
    let registration_selector = Selector::parse(".serviceworker-registration").unwrap();
    let registrations: Vec<_> = document.select(&registration_selector).collect();
    if !registrations.is_empty() {
        let scope_value_selector = Selector::parse(".serviceworker-scope .value").unwrap();
        let scope_selector = Selector::parse(".serviceworker-scope").unwrap();
        let status_value_selector = Selector::parse(".serviceworker-status .value").unwrap();
        let status_selector = Selector::parse(".serviceworker-status").unwrap();

        for registration in registrations {
            let Some(scope) = first_text(registration, &scope_value_selector)
                .or_else(|| first_text(registration, &scope_selector))
            else {
                continue;
            };
            let status = first_text(registration, &status_value_selector)
                .or_else(|| first_text(registration, &status_selector))
                .unwrap_or_else(|| "unknown".to_string());
            let is_active = status.to_ascii_lowercase().contains("activ");
            parsed.service_workers.push(ServiceWorkerRecord {
                origin: normalize_origin(&scope),
                scope,
                status,
                is_active,
            });
        }
        return;
    }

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

fn parse_extensions(page: &crate::model::RawPage, parsed: &mut ParsedSnapshot) {
    if let Some(structured) = &page.structured {
        for extension in &structured.extensions {
            parsed.extensions.insert(
                extension.id.clone(),
                ExtensionRecord {
                    id: extension.id.clone(),
                    name: extension
                        .name
                        .clone()
                        .filter(|value| !value.is_empty())
                        .unwrap_or_else(|| extension.id.clone()),
                },
            );
        }
        if !structured.extensions.is_empty() {
            return;
        }
    }

    let document = Html::parse_document(&page.html);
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

fn first_text(parent: ElementRef<'_>, selector: &Selector) -> Option<String> {
    parent
        .select(selector)
        .next()
        .map(|node| text_of(node.text()))
        .filter(|value| !value.is_empty())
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

    #[test]
    fn parses_current_edge_quota_usage_table_without_summary_rows() {
        let raw = RawSnapshot {
            captured_at: "2026-05-14T00:00:00.000Z".to_string(),
            browser: "edge".to_string(),
            pages: crate::model::RawPages {
                quota_internals: crate::model::RawPage {
                    url: "edge://quota-internals".to_string(),
                    html: r#"
                        <table class="disk-availability-table">
                          <tbody>
                            <tr>
                              <td class="total-space">228.27 GB</td>
                              <td class="available-space">11.72 GB</td>
                              <td class="global-and-unlimited-usage">4222140533 B</td>
                              <td class="temp-pool-size">182.62 GB</td>
                            </tr>
                          </tbody>
                        </table>
                        <table>
                          <thead>
                            <tr>
                              <th>Storage Key</th><th>Bucket</th><th>Usage (B)</th>
                              <th>Use Count</th><th>Last Accessed</th><th>Last Modified</th>
                            </tr>
                          </thead>
                          <tbody id="usage-and-quota-tbody">
                            <tr class="usage-and-quota-template-row">
                              <td class="storage-key" rowspan="1">https://example.com/</td>
                              <td class="bucket">_default</td>
                              <td class="usage">1048576</td>
                              <td class="use-count">42</td>
                              <td class="last-accessed">5/14/2026, 1:49:45 PM GMT+8</td>
                              <td class="last-modified">5/14/2026, 1:47:34 PM GMT+8</td>
                            </tr>
                          </tbody>
                        </table>
                    "#
                    .to_string(),
                    structured: None,
                },
                service_worker_internals: crate::model::RawPage {
                    url: "edge://serviceworker-internals".to_string(),
                    html: String::new(),
                    structured: None,
                },
                extensions: crate::model::RawPage {
                    url: "edge://extensions".to_string(),
                    html: String::new(),
                    structured: None,
                },
            },
        };

        let parsed = parse_snapshot(&raw);

        assert_eq!(parsed.quota_records.len(), 1);
        assert_eq!(parsed.quota_records[0].origin.value, "https://example.com");
        assert_eq!(parsed.quota_records[0].usage_bytes, 1_048_576);
        assert_eq!(parsed.quota_records[0].cache_storage_bytes, 0);
        assert!(parsed.warnings.is_empty());
    }

    #[test]
    fn parses_current_edge_service_worker_items() {
        let raw = RawSnapshot {
            captured_at: "2026-05-14T00:00:00.000Z".to_string(),
            browser: "edge".to_string(),
            pages: crate::model::RawPages {
                quota_internals: crate::model::RawPage {
                    url: "edge://quota-internals".to_string(),
                    html: String::new(),
                    structured: None,
                },
                service_worker_internals: crate::model::RawPage {
                    url: "edge://serviceworker-internals".to_string(),
                    html: r#"
                        <div class="serviceworker-item">
                          <div class="serviceworker-registration">
                            <div class="serviceworker-scope">
                              <span>Scope:</span>
                              <span class="value">https://example.com/app/</span>
                            </div>
                            <div class="serviceworker-version">
                              <div class="serviceworker-status">
                                <span>Installation Status:</span>
                                <span class="value">ACTIVATED</span>
                              </div>
                            </div>
                          </div>
                        </div>
                    "#
                    .to_string(),
                    structured: None,
                },
                extensions: crate::model::RawPage {
                    url: "edge://extensions".to_string(),
                    html: String::new(),
                    structured: None,
                },
            },
        };

        let parsed = parse_snapshot(&raw);

        assert_eq!(parsed.service_workers.len(), 1);
        assert_eq!(parsed.service_workers[0].scope, "https://example.com/app/");
        assert!(parsed.service_workers[0].is_active);
    }

    #[test]
    fn parses_structured_extension_records_from_collector() {
        let input = r#"{
          "capturedAt": "2026-05-14T00:00:00.000Z",
          "browser": "edge",
          "pages": {
            "quotaInternals": { "url": "edge://quota-internals", "html": "" },
            "serviceWorkerInternals": { "url": "edge://serviceworker-internals", "html": "" },
            "extensions": {
              "url": "edge://extensions",
              "html": "",
              "structured": {
                "extensions": [
                  { "id": "abc123def456", "name": "Sample Extension" }
                ]
              }
            }
          }
        }"#;

        let parsed = parse_raw_json(input).unwrap();

        assert_eq!(parsed.extensions["abc123def456"].name, "Sample Extension");
    }
}
