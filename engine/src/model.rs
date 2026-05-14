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
    #[serde(default)]
    pub structured: Option<RawPageStructured>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawPageStructured {
    #[serde(default)]
    pub extensions: Vec<RawExtensionInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawExtensionInfo {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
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
