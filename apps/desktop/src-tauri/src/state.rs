//! Application state shared between Tauri commands, webview event
//! handlers, and the background suspension task.
//!
//! Locking rule: never hold the TabManager lock while creating or
//! destroying a webview — engine callbacks fire during those operations
//! and need the manager. Commands snapshot what they need, drop the lock,
//! perform engine work, then re-acquire to record the outcome.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use browser_core::{TabManager, TabStatus};
use privacy_engine::PrivacyEngine;
use security_engine::PermissionPolicy;
use serde::Serialize;
use storage_engine::Database;
use tauri::Webview;

pub const PROFILE_ID: &str = "default";
pub const SHELL_LABEL: &str = "main";
pub const DEFAULT_SEARCH_TEMPLATE: &str = "https://duckduckgo.com/?q={}";
pub const DEFAULT_HOMEPAGE: &str = "https://duckduckgo.com/";
pub const DEFAULT_SUSPEND_TIMEOUT_SECS: i64 = 300;

#[derive(Debug, Clone)]
pub struct Layout {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 112.0,
            width: 1280.0,
            height: 708.0,
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub manager: Arc<Mutex<TabManager>>,
    pub privacy: PrivacyEngine,
    pub permissions: Arc<Mutex<PermissionPolicy>>,
    pub db: Arc<Database>,
    /// Live content webviews keyed by tab id. Suspended/crashed-closed
    /// tabs have no entry (that is what frees their memory).
    pub webviews: Arc<Mutex<HashMap<String, Webview>>>,
    /// url -> download record id, for reconciling Finished events.
    pub downloads_by_url: Arc<Mutex<HashMap<String, String>>>,
    pub layout: Arc<Mutex<Layout>>,
    pub settings: Arc<Mutex<HashMap<String, String>>>,
    pub profile_id: String,
    pub engine_data_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub started_at: Instant,
}

impl AppState {
    pub fn setting(&self, key: &str) -> Option<String> {
        self.settings.lock().ok().and_then(|m| m.get(key).cloned())
    }

    pub fn search_template(&self) -> String {
        self.setting("search_engine")
            .filter(|s| s.contains("{}"))
            .unwrap_or_else(|| DEFAULT_SEARCH_TEMPLATE.to_string())
    }

    pub fn homepage(&self) -> String {
        self.setting("homepage")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_HOMEPAGE.to_string())
    }

    pub fn suspend_timeout_secs(&self) -> i64 {
        self.setting("suspend_timeout_secs")
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|v| *v >= 30)
            .unwrap_or(DEFAULT_SUSPEND_TIMEOUT_SECS)
    }

    pub fn persist_snapshot(&self) {
        let json = {
            let manager = match self.manager.lock() {
                Ok(m) => m,
                Err(_) => return,
            };
            let snapshot = manager.snapshot(&self.profile_id);
            match serde_json::to_string(&snapshot) {
                Ok(j) => j,
                Err(e) => {
                    tracing::warn!(error = %e, "snapshot serialization failed");
                    return;
                }
            }
        };
        if let Err(e) =
            self.db
                .save_session_snapshot(&self.profile_id, &json, browser_core::now_unix())
        {
            tracing::warn!(error = %e, "snapshot persist failed");
        }
    }
}

/// IPC view of a tab (serialized to the shell frontend).
#[derive(Debug, Clone, Serialize)]
pub struct TabInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub status: String,
    pub active: bool,
    pub pinned: bool,
    pub private: bool,
    pub group_id: Option<String>,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}

impl TabInfo {
    pub fn from_manager(manager: &TabManager) -> Vec<TabInfo> {
        manager
            .tabs()
            .iter()
            .filter(|t| t.status != TabStatus::Destroyed)
            .map(|t| TabInfo {
                id: t.id.to_string(),
                url: t.url.clone(),
                title: t.title.clone(),
                status: format!("{:?}", t.status).to_lowercase(),
                active: Some(t.id) == manager.active_id(),
                pinned: t.pinned,
                private: t.private,
                group_id: t.group_id.map(|g| g.to_string()),
                can_go_back: t.history.can_go_back(),
                can_go_forward: t.history.can_go_forward(),
            })
            .collect()
    }
}

pub fn tab_label(tab_id: &str) -> String {
    format!("tab-{tab_id}")
}

pub fn tab_id_from_label(label: &str) -> Option<String> {
    label.strip_prefix("tab-").map(|s| s.to_string())
}

/// Built-in tracker domains (sample-grade list for v1).
/// Full EasyPrivacy conversion with daily signed updates is decision
/// D-05 (pending); this list is embedded so blocking is active by
/// default without any network fetch (PRD 6.2/6.9).
pub const BUILTIN_TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "facebook.net",
    "connect.facebook.net",
    "analytics.twitter.com",
    "static.ads-twitter.com",
    "ads.yahoo.com",
    "adservice.google.com",
    "scorecardresearch.com",
    "quantserve.com",
    "moatads.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "adnxs.com",
    "amazon-adsystem.com",
    "adsystem.amazon.com",
    "mathtag.com",
    "tapad.com",
    "rlcdn.com",
    "everesttech.net",
    "invitemedia.com",
    "2mdn.net",
    "adform.net",
    "smartadserver.com",
    "casalemedia.com",
    "openx.net",
];

/// Resolve the per-profile data directory.
/// Override with MAGNOA_PROFILE_DIR (used by validation runs/tests);
/// otherwise XDG_DATA_HOME or ~/.local/share, under magnoa/profiles/default.
pub fn profile_dir() -> PathBuf {
    if let Ok(p) = std::env::var("MAGNOA_PROFILE_DIR") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    let base = std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from(".local/share"));
    base.join("magnoa").join("profiles").join(PROFILE_ID)
}

pub fn downloads_dir() -> PathBuf {
    if let Ok(p) = std::env::var("XDG_DOWNLOAD_DIR") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    // xdg-user-dir result is commonly ~/Downloads; reading user-dirs.dirs
    // avoids a dependency for this one path.
    if let Ok(home) = std::env::var("HOME") {
        let cfg = PathBuf::from(&home).join(".config/user-dirs.dirs");
        if let Ok(text) = std::fs::read_to_string(&cfg) {
            for line in text.lines() {
                if let Some(rest) = line.trim().strip_prefix("XDG_DOWNLOAD_DIR=") {
                    let path = rest.trim().trim_matches('"').replace("$HOME", &home);
                    if !path.is_empty() {
                        return PathBuf::from(path);
                    }
                }
            }
        }
        return PathBuf::from(home).join("Downloads");
    }
    PathBuf::from("Downloads")
}
