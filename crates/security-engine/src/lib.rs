//! Security policy core (PRD Bab 6.3, 6.9, FR-09, FR-04).
//!
//! Permission decisions default to DENY; unknown origins never implicitly
//! allow. Download risk classification is advisory: the browser warns and
//! never auto-executes, regardless of the classification.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use url::Url;

/// Website permission categories (FR-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionKind {
    Camera,
    Microphone,
    Location,
    Notifications,
}

impl PermissionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PermissionKind::Camera => "camera",
            PermissionKind::Microphone => "microphone",
            PermissionKind::Location => "location",
            PermissionKind::Notifications => "notifications",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "camera" => Some(PermissionKind::Camera),
            "microphone" => Some(PermissionKind::Microphone),
            "location" => Some(PermissionKind::Location),
            "notifications" => Some(PermissionKind::Notifications),
            _ => None,
        }
    }

    pub fn all() -> [PermissionKind; 4] {
        [
            PermissionKind::Camera,
            PermissionKind::Microphone,
            PermissionKind::Location,
            PermissionKind::Notifications,
        ]
    }
}

/// Effective permission outcome. There is deliberately no implicit allow:
/// `Deny` is both the stored answer and the default for unknown requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionDecision {
    Allow,
    Deny,
    /// No stored decision; the UI must prompt the user explicitly.
    Prompt,
}

/// In-memory permission policy (host persists grants via storage-engine).
#[derive(Debug, Clone, Default)]
pub struct PermissionPolicy {
    grants: HashMap<(String, PermissionKind), bool>,
}

impl PermissionPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn decision(&self, origin: &str, kind: PermissionKind) -> PermissionDecision {
        match self.grants.get(&(origin.to_string(), kind)) {
            Some(true) => PermissionDecision::Allow,
            Some(false) => PermissionDecision::Deny,
            None => PermissionDecision::Prompt,
        }
    }

    /// The answer the engine must receive *without* asking the user:
    /// deny unless a grant was remembered. (Unknown fresh requests go
    /// through the prompt flow in the host instead of calling this.)
    pub fn effective_without_prompt(&self, origin: &str, kind: PermissionKind) -> bool {
        self.grants
            .get(&(origin.to_string(), kind))
            .copied()
            .unwrap_or(false)
    }

    /// Record a user answer. With `remember == false` nothing is stored
    /// (one-time decision) — the caller applies the returned decision only.
    pub fn respond(
        &mut self,
        origin: &str,
        kind: PermissionKind,
        allow: bool,
        remember: bool,
    ) -> PermissionDecision {
        if remember {
            self.grants.insert((origin.to_string(), kind), allow);
        }
        if allow {
            PermissionDecision::Allow
        } else {
            PermissionDecision::Deny
        }
    }

    pub fn revoke(&mut self, origin: &str, kind: PermissionKind) -> bool {
        self.grants.remove(&(origin.to_string(), kind)).is_some()
    }

    pub fn revoke_origin(&mut self, origin: &str) -> usize {
        let before = self.grants.len();
        self.grants.retain(|(o, _), _| o != origin);
        before - self.grants.len()
    }

    pub fn grants(&self) -> Vec<(String, PermissionKind, bool)> {
        let mut v: Vec<_> = self
            .grants
            .iter()
            .map(|((o, k), a)| (o.clone(), *k, *a))
            .collect();
        v.sort();
        v
    }

    pub fn load_grants(
        &mut self,
        grants: impl IntoIterator<Item = (String, PermissionKind, bool)>,
    ) {
        for (origin, kind, allowed) in grants {
            self.grants.insert((origin, kind), allowed);
        }
    }
}

/// Download risk classification (FR-04 safe download handling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadRisk {
    Safe,
    Warning,
    Dangerous,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadAssessment {
    pub risk: DownloadRisk,
    /// Human-readable reason shown in the UI; `None` when Safe.
    pub reason: Option<String>,
}

const DANGEROUS_EXTS: &[&str] = &[
    "exe", "msi", "dmg", "pkg", "deb", "rpm", "apk", "bat", "cmd", "ps1", "scr", "com", "pif",
    "vbs", "js", "jse", "wsf", "wsh", "reg", "iso", "img",
];
const WARNING_EXTS: &[&str] = &[
    "zip", "rar", "7z", "tar", "gz", "xz", "jar", "html", "htm", "svg", "docm", "xlsm", "pptm",
    "hta", "lnk", "url",
];

pub fn assess_download(filename: &str, _url: &str) -> DownloadAssessment {
    let ext = filename
        .rsplit('.')
        .next()
        .filter(|_| filename.contains('.'))
        .unwrap_or("")
        .to_ascii_lowercase();
    if DANGEROUS_EXTS.contains(&ext.as_str()) {
        return DownloadAssessment {
            risk: DownloadRisk::Dangerous,
            reason: Some(format!(
                "Executable or disk-image type (.{ext}) can run code or modify the system. The browser will never open it for you."
            )),
        };
    }
    if WARNING_EXTS.contains(&ext.as_str()) {
        return DownloadAssessment {
            risk: DownloadRisk::Warning,
            reason: Some(format!(
                "Archive/document type (.{ext}) may contain executable content. Inspect it before opening."
            )),
        };
    }
    DownloadAssessment {
        risk: DownloadRisk::Safe,
        reason: None,
    }
}

/// Reduce an untrusted server-provided filename to a safe basename:
/// strip any directory components, control characters and leading dots,
/// cap the length. The result is what the download handler may write.
pub fn sanitize_filename(raw: &str) -> String {
    let base = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_start_matches('.')
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect::<String>();
    let base = base.trim().trim_end_matches('.');
    if base.is_empty() {
        return "download".to_string();
    }
    if base.chars().count() > 128 {
        base.chars().take(128).collect()
    } else {
        base.to_string()
    }
}

/// Host-suffix matcher for known-malicious URLs (PRD 6.3 item 5).
/// The host wires a daily-updated domain list into this; URL paths are
/// never sent anywhere by this check itself.
#[derive(Debug, Clone, Default)]
pub struct MaliciousUrlFilter {
    hosts: std::collections::HashSet<String>,
}

impl MaliciousUrlFilter {
    pub fn from_hosts<I: IntoIterator<Item = S>, S: AsRef<str>>(hosts: I) -> Self {
        Self {
            hosts: hosts
                .into_iter()
                .map(|h| {
                    h.as_ref()
                        .trim()
                        .trim_start_matches('.')
                        .to_ascii_lowercase()
                })
                .filter(|h| !h.is_empty())
                .collect(),
        }
    }

    pub fn is_malicious(&self, url: &str) -> bool {
        let Ok(parsed) = Url::parse(url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let host = host.to_ascii_lowercase();
        let mut candidate = host.as_str();
        loop {
            if self.hosts.contains(candidate) {
                return true;
            }
            match candidate.split_once('.') {
                Some((_, rest)) => candidate = rest,
                None => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permissions_default_to_prompt_then_deny_without_grant() {
        let p = PermissionPolicy::new();
        assert_eq!(
            p.decision("https://meet.example", PermissionKind::Camera),
            PermissionDecision::Prompt
        );
        // The engine-facing answer with no stored grant must be deny.
        assert!(!p.effective_without_prompt("https://meet.example", PermissionKind::Camera));
    }

    #[test]
    fn remembered_grant_persists_and_revokes() {
        let mut p = PermissionPolicy::new();
        p.respond(
            "https://meet.example",
            PermissionKind::Microphone,
            true,
            true,
        );
        assert_eq!(
            p.decision("https://meet.example", PermissionKind::Microphone),
            PermissionDecision::Allow
        );
        assert!(p.revoke("https://meet.example", PermissionKind::Microphone));
        assert_eq!(
            p.decision("https://meet.example", PermissionKind::Microphone),
            PermissionDecision::Prompt
        );
    }

    #[test]
    fn one_time_answer_is_not_stored() {
        let mut p = PermissionPolicy::new();
        let d = p.respond("https://x.example", PermissionKind::Location, true, false);
        assert_eq!(d, PermissionDecision::Allow);
        assert_eq!(
            p.decision("https://x.example", PermissionKind::Location),
            PermissionDecision::Prompt
        );
    }

    #[test]
    fn revoke_origin_removes_all_kinds() {
        let mut p = PermissionPolicy::new();
        for kind in PermissionKind::all() {
            p.respond("https://a.example", kind, true, true);
        }
        p.respond("https://b.example", PermissionKind::Camera, true, true);
        assert_eq!(p.revoke_origin("https://a.example"), 4);
        assert_eq!(p.grants().len(), 1);
    }

    #[test]
    fn download_risk_classification() {
        assert_eq!(
            assess_download("setup.exe", "").risk,
            DownloadRisk::Dangerous
        );
        assert_eq!(
            assess_download("archive.ZIP", "").risk,
            DownloadRisk::Warning
        );
        assert_eq!(assess_download("photo.png", "").risk, DownloadRisk::Safe);
        assert_eq!(assess_download("README", "").risk, DownloadRisk::Safe);
        assert!(assess_download("setup.exe", "").reason.is_some());
    }

    #[test]
    fn filename_sanitization_strips_paths() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename("C:\\evil\\file.exe"), "file.exe");
        assert_eq!(sanitize_filename("..."), "download");
        assert_eq!(sanitize_filename("my file?.pdf"), "my file_.pdf");
        assert!(sanitize_filename(&"a".repeat(200)).chars().count() <= 128);
    }

    #[test]
    fn malicious_host_suffix_match() {
        let f = MaliciousUrlFilter::from_hosts(["bad.example"]);
        assert!(f.is_malicious("https://bad.example/x"));
        assert!(f.is_malicious("https://sub.bad.example/x"));
        assert!(!f.is_malicious("https://good.example/bad.example"));
        assert!(!f.is_malicious("not a url"));
    }
}
