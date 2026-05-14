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
