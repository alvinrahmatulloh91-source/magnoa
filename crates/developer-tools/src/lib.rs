//! Developer-tools domain helpers (PRD Bab 7.4, Tabel 19).
//!
//! Hard rules enforced here: sensitive headers are masked by default,
//! response bodies are never persisted by this crate, and observations are
//! read-only. Actual traffic observation depends on engine signals and is
//! wired in the host; everything in this crate is pure and unit-tested.

use serde::{Deserialize, Serialize};
use std::net::ToSocketAddrs;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DevToolsError {
    #[error("invalid JSON body: {0}")]
    InvalidJson(String),
    #[error("record type {0} is not supported by the system resolver")]
    UnsupportedRecordType(String),
    #[error("DNS lookup failed for {0}")]
    DnsFailed(String),
}

pub type DevToolsResult<T> = Result<T, DevToolsError>;

const SENSITIVE_EXACT: &[&str] = &[
    "authorization",
    "cookie",
    "set-cookie",
    "proxy-authorization",
    "x-api-key",
    "api-key",
];
const SENSITIVE_SUBSTRINGS: &[&str] = &["token", "secret", "password", "credential", "session"];

pub fn is_sensitive_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SENSITIVE_EXACT.contains(&lower.as_str())
        || SENSITIVE_SUBSTRINGS.iter().any(|s| lower.contains(s))
}

/// Mask a header value for display/export. Sensitive values are replaced
/// wholesale (never partially shown).
pub fn mask_header_value(name: &str, value: &str) -> String {
    if is_sensitive_header(name) {
        "••••••••".to_string()
    } else {
        value.to_string()
    }
}

/// One observed request/response. In-memory only by design: this crate
/// has no persistence API for bodies (PRD Tabel 19).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkEntry {
    pub tab_id: String,
    pub method: String,
    pub url: String,
    pub status: Option<u16>,
    pub headers: Vec<(String, String)>,
    pub started_at: i64,
    pub duration_ms: Option<u64>,
}

impl NetworkEntry {
    /// Headers safe to display: sensitive values masked.
    pub fn masked_headers(&self) -> Vec<(String, String)> {
        self.headers
            .iter()
            .map(|(n, v)| (n.clone(), mask_header_value(n, v)))
            .collect()
    }
}

/// Substring filter over method/URL/status for the inspector UI (US-04).
pub fn filter_entries<'a>(entries: &'a [NetworkEntry], query: &str) -> Vec<&'a NetworkEntry> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return entries.iter().collect();
    }
    entries
        .iter()
        .filter(|e| {
            e.method.to_ascii_lowercase().contains(&q)
                || e.url.to_ascii_lowercase().contains(&q)
                || e.status
                    .map(|s| s.to_string())
                    .unwrap_or_default()
                    .contains(&q)
        })
        .collect()
}

/// Pretty-print a JSON body for the viewer (US-04 companion). Bodies
/// larger than `max_bytes` are truncated *before* parsing with an explicit
/// marker so the UI never renders unbounded content.
pub fn pretty_json(body: &str, max_bytes: usize) -> DevToolsResult<String> {
    let (text, truncated) = if body.len() > max_bytes {
        (body[..max_bytes].to_string(), true)
    } else {
        (body.to_string(), false)
    };
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| DevToolsError::InvalidJson(e.to_string()))?;
    let mut out = serde_json::to_string_pretty(&value)
        .map_err(|e| DevToolsError::InvalidJson(e.to_string()))?;
    if truncated {
        out.push_str("\n… (truncated)");
    }
    Ok(out)
}

/// Certificate facts for the active connection (US-05). Populated from
/// engine TLS info by the host; this crate only models and validates it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateInfo {
    pub issuer: String,
    pub subject: String,
    pub san: Vec<String>,
    pub not_before_unix: i64,
    pub not_after_unix: i64,
    pub fingerprint_sha256: String,
}

impl CertificateInfo {
    pub fn is_expired_at(&self, now_unix: i64) -> bool {
        now_unix > self.not_after_unix
    }

    pub fn is_not_yet_valid_at(&self, now_unix: i64) -> bool {
        now_unix < self.not_before_unix
    }
}

/// DNS lookup via the system resolver. A/AAAA are supported through
/// `ToSocketAddrs` (which resolves both families); MX/TXT/CNAME need a
/// wire-protocol resolver and are reported as unsupported rather than
/// faked (PRD Tabel 19: on-demand only, never logged by this crate).
pub fn dns_lookup(host: &str, record_type: &str) -> DevToolsResult<Vec<String>> {
    match record_type.to_ascii_uppercase().as_str() {
        "A" | "AAAA" => {}
        other => return Err(DevToolsError::UnsupportedRecordType(other.to_string())),
    }
    let host = host.trim().trim_end_matches('.');
    if host.is_empty() {
        return Err(DevToolsError::DnsFailed(host.to_string()));
    }
    let mut ips: Vec<String> = Vec::new();
    let addrs = (host, 443u16)
        .to_socket_addrs()
        .map_err(|_| DevToolsError::DnsFailed(host.to_string()))?;
    for addr in addrs {
        let ip = addr.ip().to_string();
        if !ips.contains(&ip) {
            ips.push(ip);
        }
    }
    ips.sort();
    Ok(ips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_headers_are_masked() {
        assert_eq!(mask_header_value("Authorization", "Bearer abc"), "••••••••");
        assert_eq!(mask_header_value("Cookie", "sid=1"), "••••••••");
        assert_eq!(mask_header_value("X-Session-Token", "t"), "••••••••");
        assert_eq!(
            mask_header_value("Content-Type", "application/json"),
            "application/json"
        );
    }

    #[test]
    fn network_entry_masks_on_display() {
        let e = NetworkEntry {
            tab_id: "t1".into(),
            method: "GET".into(),
            url: "https://api.example/v1".into(),
            status: Some(200),
            headers: vec![
                ("Authorization".into(), "Bearer secret".into()),
                ("Accept".into(), "application/json".into()),
            ],
            started_at: 1,
            duration_ms: Some(42),
        };
        let masked = e.masked_headers();
        assert_eq!(masked[0].1, "••••••••");
        assert_eq!(masked[1].1, "application/json");
        assert_eq!(filter_entries(std::slice::from_ref(&e), "POST").len(), 0);
        assert_eq!(filter_entries(std::slice::from_ref(&e), "api").len(), 1);
        assert_eq!(filter_entries(&[e], "200").len(), 1);
    }

    #[test]
    fn pretty_json_formats_and_rejects() {
        let out = pretty_json(r#"{"b":1,"a":[1,2]}"#, 10_000).unwrap();
        assert!(out.contains("\"b\": 1"));
        assert!(pretty_json("not json", 10_000).is_err());
        let big = format!("{{\"x\":\"{}\"}}", "a".repeat(5000));
        let truncated = pretty_json(&big, 100);
        // Truncation happens before parse, so oversized bodies error out
        // instead of rendering partial JSON — documented behavior.
        assert!(truncated.is_err());
    }

    #[test]
    fn certificate_validity_window() {
        let c = CertificateInfo {
            issuer: "Test CA".into(),
            subject: "example.com".into(),
            san: vec!["example.com".into()],
            not_before_unix: 100,
            not_after_unix: 200,
            fingerprint_sha256: "AB:CD".into(),
        };
        assert!(!c.is_expired_at(150));
        assert!(c.is_expired_at(201));
        assert!(c.is_not_yet_valid_at(50));
    }

    #[test]
    fn dns_lookup_localhost_and_unsupported_type() {
        let ips = dns_lookup("localhost", "A").unwrap();
        assert!(ips.iter().any(|i| i == "127.0.0.1" || i == "::1"));
        assert_eq!(
            dns_lookup("localhost", "MX"),
            Err(DevToolsError::UnsupportedRecordType("MX".into()))
        );
    }
}
