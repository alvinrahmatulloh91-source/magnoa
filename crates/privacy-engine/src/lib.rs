//! Privacy policy core (PRD Bab 6.2, 6.9).
//!
//! Pure policy: given a URL and the per-site level it decides whether a
//! navigation is allowed, blocked as a tracker, or upgraded to HTTPS.
//! The host applies these decisions to the signals the engine exposes
//! (navigation handler). Subresource filtering through WebKit's content
//! filter store is a platform-adapter concern; see
//! `docs/planning/TECHNICAL_FEASIBILITY.md` and KNOWN_LIMITATIONS.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use url::Url;

/// Per-site protection level (Keputusan D: strict-compatible by default,
/// maximum strictness as an explicit opt-in, loosening only per-site).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProtectionLevel {
    /// Maximum blocking; some sites may break. Explicit opt-in only.
    Strict,
    /// Strict-by-default with compatibility: block known trackers and
    /// third-party cookies, upgrade HTTP, honor per-site exceptions.
    #[default]
    Standard,
    /// User-lowered protection for one origin (breakage escape hatch).
    Permissive,
}

impl ProtectionLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProtectionLevel::Strict => "strict",
            ProtectionLevel::Standard => "standard",
            ProtectionLevel::Permissive => "permissive",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "strict" => Some(ProtectionLevel::Strict),
            "standard" => Some(ProtectionLevel::Standard),
            "permissive" => Some(ProtectionLevel::Permissive),
            _ => None,
        }
    }
}

/// Outcome of a navigation policy decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationDecision {
    Allow,
    /// Known tracker host; navigation/subresource must be blocked.
    BlockTracker,
    /// HTTP URL that must be upgraded; payload is the https URL.
    UpgradeHttps(String),
}

/// Host-suffix tracker filter (domain list, e.g. derived from EasyPrivacy).
/// Matching is suffix-based: `tracker.example` also matches
/// `sub.tracker.example`. Rules with `@@` (exceptions) and cosmetic rules
/// are ignored by the parser; the full WebKit content-filter conversion
/// pipeline is tracked as decision D-05 in the planning docs.
#[derive(Debug, Clone, Default)]
pub struct TrackerFilter {
    domains: HashSet<String>,
}

impl TrackerFilter {
    /// Parse Adblock-style lines: `||domain^`, `domain`, comments (`!`, `#`).
    pub fn from_adblock_lines<I: IntoIterator<Item = S>, S: AsRef<str>>(lines: I) -> Self {
        let mut domains = HashSet::new();
        for line in lines {
            let raw = line.as_ref().trim();
            if raw.is_empty()
                || raw.starts_with('!')
                || raw.starts_with('#')
                || raw.starts_with("@@")
            {
                continue;
            }
            let mut d = raw.trim_start_matches("||").trim_end_matches('^');
            d = d.split('/').next().unwrap_or(d);
            let d = d.trim_start_matches('.').to_ascii_lowercase();
            if d.contains('.') && !d.contains('*') && !d.contains(' ') {
                domains.insert(d);
            }
        }
        Self { domains }
    }

    pub fn from_domains<I: IntoIterator<Item = S>, S: AsRef<str>>(domains: I) -> Self {
        Self {
            domains: domains
                .into_iter()
                .map(|d| {
                    d.as_ref()
                        .trim()
                        .trim_start_matches('.')
                        .to_ascii_lowercase()
                })
                .filter(|d| !d.is_empty())
                .collect(),
        }
    }

    pub fn is_tracker_host(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        let mut candidate = host.as_str();
        loop {
            if self.domains.contains(candidate) {
                return true;
            }
            match candidate.split_once('.') {
                Some((_, rest)) => candidate = rest,
                None => return false,
            }
        }
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }
}

/// Aggregate blocking statistics shown in the Privacy Center (US-02).
/// Counts only; never stores visited URLs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilterStats {
    pub total_blocked: u64,
    pub https_upgrades: u64,
    pub blocked_per_site: HashMap<String, u64>,
}

/// The privacy policy engine. Cheap to clone (filter behind Arc) because
/// the navigation handler closure needs its own handle.
#[derive(Debug, Clone)]
pub struct PrivacyEngine {
    filter: Arc<TrackerFilter>,
    default_level: ProtectionLevel,
    site_overrides: Arc<std::sync::RwLock<HashMap<String, ProtectionLevel>>>,
    stats: Arc<std::sync::Mutex<FilterStats>>,
}

impl Default for PrivacyEngine {
    fn default() -> Self {
        Self::new(TrackerFilter::default())
    }
}

impl PrivacyEngine {
    pub fn new(filter: TrackerFilter) -> Self {
        Self {
            filter: Arc::new(filter),
            default_level: ProtectionLevel::Standard,
            site_overrides: Arc::new(std::sync::RwLock::new(HashMap::new())),
            stats: Arc::new(std::sync::Mutex::new(FilterStats::default())),
        }
    }

    pub fn with_default_level(mut self, level: ProtectionLevel) -> Self {
        self.default_level = level;
        self
    }

    pub fn filter(&self) -> &TrackerFilter {
        &self.filter
    }

    pub fn set_site_level(&self, origin: &str, level: ProtectionLevel) {
        if let Ok(mut map) = self.site_overrides.write() {
            map.insert(origin.to_string(), level);
        }
    }

    pub fn site_level(&self, origin: &str) -> Option<ProtectionLevel> {
        self.site_overrides
            .read()
            .ok()
            .and_then(|m| m.get(origin).copied())
    }

    pub fn remove_site_level(&self, origin: &str) -> bool {
        self.site_overrides
            .write()
            .map(|mut m| m.remove(origin).is_some())
            .unwrap_or(false)
    }

    pub fn site_overrides(&self) -> HashMap<String, ProtectionLevel> {
        self.site_overrides
            .read()
            .map(|m| m.clone())
            .unwrap_or_default()
    }

    pub fn level_for_url(&self, url: &str) -> ProtectionLevel {
        match origin_of(url) {
            Some(origin) => self.site_level(&origin).unwrap_or(self.default_level),
            None => self.default_level,
        }
    }

    /// Decide a navigation. Order matters (PRD 6.9): HTTPS upgrade first
    /// (except loopback), then tracker blocking unless the site is
    /// explicitly permissive.
    pub fn decide_navigation(&self, url: &str) -> NavigationDecision {
        let Ok(parsed) = Url::parse(url) else {
            return NavigationDecision::Allow;
        };
        let host = parsed.host_str().unwrap_or_default().to_string();
        if host.is_empty() {
            return NavigationDecision::Allow;
        }
        let level = self.level_for_url(url);

        if parsed.scheme() == "http"
            && !is_loopback_host(&host)
            && level != ProtectionLevel::Permissive
        {
            if let Some(upgraded) = upgrade_to_https(url) {
                self.record_upgrade();
                return NavigationDecision::UpgradeHttps(upgraded);
            }
        }

        if level != ProtectionLevel::Permissive && self.filter.is_tracker_host(&host) {
            self.record_block(&host);
            return NavigationDecision::BlockTracker;
        }

        NavigationDecision::Allow
    }

    /// Third-party cookie policy (PRD 6.2): blocked by default at
    /// Standard/Strict, allowed only when the user lowered the site level.
    pub fn allow_third_party_cookie(&self, url: &str, is_third_party: bool) -> bool {
        if !is_third_party {
            return true;
        }
        self.level_for_url(url) == ProtectionLevel::Permissive
    }

    pub fn stats(&self) -> FilterStats {
        self.stats.lock().map(|s| s.clone()).unwrap_or_default()
    }

    fn record_block(&self, host: &str) {
        if let Ok(mut s) = self.stats.lock() {
            s.total_blocked += 1;
            *s.blocked_per_site.entry(host.to_string()).or_insert(0) += 1;
        }
    }

    fn record_upgrade(&self) {
        if let Ok(mut s) = self.stats.lock() {
            s.https_upgrades += 1;
        }
    }
}

/// `scheme://host[:port]` for a URL, or None if it has no host.
pub fn origin_of(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    match parsed.port() {
        Some(port) => Some(format!("{}://{}:{}", parsed.scheme(), host, port)),
        None => Some(format!("{}://{}", parsed.scheme(), host)),
    }
}

pub fn host_of(url: &str) -> Option<String> {
    Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
}

pub fn is_loopback_host(host: &str) -> bool {
    let h = host.trim_matches(['[', ']']);
    h == "localhost"
        || h == "::1"
        || h.starts_with("127.")
        || h.ends_with(".local")
        || h.ends_with(".localhost")
}

/// Rewrite an http URL to https. Returns None for non-http/loopback or
/// unparseable input. HSTS is the engine's job (PRD 6.9); this is only the
/// first-visit upgrade.
pub fn upgrade_to_https(url: &str) -> Option<String> {
    let mut parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "http" {
        return None;
    }
    if is_loopback_host(parsed.host_str()?) {
        return None;
    }
    parsed.set_scheme("https").ok()?;
    // Drop an explicit :80 (default http port) — url crate keeps it visible
    // otherwise; 443 is the https default and is hidden by the serializer.
    Some(parsed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> PrivacyEngine {
        PrivacyEngine::new(TrackerFilter::from_domains([
            "tracker.example",
            "ads.network.example",
        ]))
    }

    #[test]
    fn blocks_tracker_and_subdomains() {
        let e = engine();
        assert_eq!(
            e.decide_navigation("https://tracker.example/pixel"),
            NavigationDecision::BlockTracker
        );
        assert_eq!(
            e.decide_navigation("https://sub.tracker.example/pixel"),
            NavigationDecision::BlockTracker
        );
        assert_eq!(
            e.decide_navigation("https://www.example.com/"),
            NavigationDecision::Allow
        );
    }

    #[test]
    fn upgrades_http_except_loopback() {
        let e = engine();
        assert_eq!(
            e.decide_navigation("http://example.com/page"),
            NavigationDecision::UpgradeHttps("https://example.com/page".into())
        );
        assert_eq!(
            e.decide_navigation("http://localhost:8000/"),
            NavigationDecision::Allow
        );
        assert_eq!(
            e.decide_navigation("http://127.0.0.1:8000/"),
            NavigationDecision::Allow
        );
    }

    #[test]
    fn permissive_site_bypasses_blocking_and_upgrade() {
        let e = engine();
        e.set_site_level("https://tracker.example", ProtectionLevel::Permissive);
        // stored under https origin; http variant resolves via origin scheme
        e.set_site_level("http://tracker.example", ProtectionLevel::Permissive);
        assert_eq!(
            e.decide_navigation("http://tracker.example/x"),
            NavigationDecision::Allow
        );
        assert_eq!(
            e.decide_navigation("https://tracker.example/x"),
            NavigationDecision::Allow
        );
    }

    #[test]
    fn upgrade_helper_only_for_http() {
        assert_eq!(upgrade_to_https("https://a.example"), None);
        assert_eq!(
            upgrade_to_https("http://a.example"),
            Some("https://a.example/".into())
        );
        assert_eq!(
            upgrade_to_https("http://a.example:80/x"),
            Some("https://a.example/x".into())
        );
        assert_eq!(upgrade_to_https("http://localhost/x"), None);
    }

    #[test]
    fn third_party_cookie_default_blocked() {
        let e = engine();
        assert!(!e.allow_third_party_cookie("https://shop.example", true));
        assert!(e.allow_third_party_cookie("https://shop.example", false));
        e.set_site_level("https://shop.example", ProtectionLevel::Permissive);
        assert!(e.allow_third_party_cookie("https://shop.example", true));
    }

    #[test]
    fn adblock_line_parser() {
        let f = TrackerFilter::from_adblock_lines([
            "! comment",
            "||tracker.example^",
            "ads.network.example/path",
            "@@||exception.example^",
            "##.ad-banner",
            "",
        ]);
        assert_eq!(f.len(), 2);
        assert!(f.is_tracker_host("tracker.example"));
        assert!(!f.is_tracker_host("exception.example"));
    }

    #[test]
    fn stats_accumulate_counts_only() {
        let e = engine();
        let _ = e.decide_navigation("https://tracker.example/a");
        let _ = e.decide_navigation("http://example.com/");
        let s = e.stats();
        assert_eq!(s.total_blocked, 1);
        assert_eq!(s.https_upgrades, 1);
        assert_eq!(s.blocked_per_site.get("tracker.example"), Some(&1));
    }

    #[test]
    fn origin_parsing() {
        assert_eq!(
            origin_of("https://user@example.com:8443/p?q=1"),
            Some("https://example.com:8443".into())
        );
        assert_eq!(origin_of("about:blank"), None);
    }
}
