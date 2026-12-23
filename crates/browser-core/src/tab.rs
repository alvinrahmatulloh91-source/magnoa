use serde::{Deserialize, Serialize};

use crate::{GroupId, TabId, WorkspaceId};

/// Lifecycle of a single tab (PRD 10.6 / SYSTEM_DIAGRAMS tab lifecycle).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TabStatus {
    /// WebView is being created / has no usable webview yet.
    Creating,
    /// WebView exists and may be visible.
    Active,
    /// WebView destroyed to free memory; state kept for reactivation.
    Suspended,
    /// Engine/tab crashed; the application itself stays alive.
    Crashed,
    /// Closed. Kept in the type so stale references fail explicitly.
    Destroyed,
}

/// Per-tab back/forward history (in-memory; the persistent browsing
/// history lives in storage-engine and is a separate concern).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NavHistory {
    entries: Vec<String>,
    index: Option<usize>,
}

impl NavHistory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a committed navigation. Consecutive duplicates and
    /// back/forward revisits do not create new entries.
    pub fn push(&mut self, url: &str) {
        // Back/forward revisits move the index instead of truncating the
        // forward stack (hardening F6).
        if let Some(idx) = self.index {
            if self.entries.get(idx).map(|u| u.as_str()) == Some(url) {
                return;
            }
            if idx > 0 && self.entries.get(idx - 1).map(|u| u.as_str()) == Some(url) {
                self.index = Some(idx - 1);
                return;
            }
            if self.entries.get(idx + 1).map(|u| u.as_str()) == Some(url) {
                self.index = Some(idx + 1);
                return;
            }
        }
        // Navigating from the middle of the stack drops forward entries.
        if let Some(idx) = self.index {
            self.entries.truncate(idx + 1);
        }
        self.entries.push(url.to_string());
        self.index = Some(self.entries.len() - 1);
    }

    pub fn back(&mut self) -> Option<&str> {
        let idx = self.index?;
        if idx == 0 {
            return None;
        }
        self.index = Some(idx - 1);
        self.entries.get(idx - 1).map(|s| s.as_str())
    }

    pub fn forward(&mut self) -> Option<&str> {
        let idx = self.index?;
        let next = idx + 1;
        if next >= self.entries.len() {
            return None;
        }
        self.index = Some(next);
        self.entries.get(next).map(|s| s.as_str())
    }

    pub fn current(&self) -> Option<&str> {
        self.index
            .and_then(|i| self.entries.get(i).map(|s| s.as_str()))
    }

    pub fn can_go_back(&self) -> bool {
        self.index.map(|i| i > 0).unwrap_or(false)
    }

    pub fn can_go_forward(&self) -> bool {
        self.index
            .map(|i| i + 1 < self.entries.len())
            .unwrap_or(false)
    }
}

/// A named, collapsible tab group (FR-12, US-07).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGroup {
    pub id: GroupId,
    pub name: String,
    pub color: String,
    pub collapsed: bool,
}

/// One browser tab. `private == true` means the tab lives in an ephemeral
/// engine context and must never be persisted (see SessionSnapshot).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: TabId,
    pub profile_id: String,
    pub workspace_id: Option<WorkspaceId>,
    pub group_id: Option<GroupId>,
    pub url: String,
    pub title: String,
    pub status: TabStatus,
    pub pinned: bool,
    pub private: bool,
    pub last_active_at: i64,
    #[serde(default)]
    pub history: NavHistory,
}

impl Tab {
    pub fn new(profile_id: String, url: String, private: bool, now: i64) -> Self {
        let mut history = NavHistory::new();
        if !url.is_empty() {
            history.push(&url);
        }
        Self {
            id: TabId::new(),
            profile_id,
            workspace_id: None,
            group_id: None,
            url,
            title: String::new(),
            status: TabStatus::Creating,
            pinned: false,
            private,
            last_active_at: now,
            history,
        }
    }

    pub fn is_suspended(&self) -> bool {
        self.status == TabStatus::Suspended
    }
}

/// Serializable form of a tab inside a session snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabSnapshot {
    pub id: TabId,
    pub url: String,
    pub title: String,
    pub pinned: bool,
    pub group_id: Option<GroupId>,
    pub workspace_id: Option<WorkspaceId>,
}

/// Persisted session for one profile (PRD Tabel 29): exactly one current
/// snapshot per profile. Private tabs are excluded by construction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub version: u32,
    pub profile_id: String,
    pub tabs: Vec<TabSnapshot>,
    pub groups: Vec<TabGroup>,
    pub active_tab_id: Option<TabId>,
    pub saved_at: i64,
}

impl SessionSnapshot {
    pub const CURRENT_VERSION: u32 = 1;

    pub fn new(profile_id: String, saved_at: i64) -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            profile_id,
            tabs: Vec::new(),
            groups: Vec::new(),
            active_tab_id: None,
            saved_at,
        }
    }
}
