//! Magnoa browser domain core.
//!
//! Pure domain logic for tabs, groups, workspaces, navigation history and
//! session snapshots. This crate knows nothing about windows, rendering
//! engines or the filesystem storage engine; the Tauri host wires it to
//! platform webviews and to `storage-engine`.
//!
//! Privacy invariant (PRD 10.5): private tabs are never included in a
//! persisted [`SessionSnapshot`].

mod manager;
mod navigation;
mod tab;

pub use manager::{GroupId, TabManager, WorkspaceId};
pub use navigation::{is_allowed_navigation_url, resolve_navigation_input};
pub use tab::{NavHistory, SessionSnapshot, Tab, TabGroup, TabSnapshot, TabStatus};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Stable identifier of a tab within an application run (and in snapshots).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TabId(pub Uuid);

impl TabId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for TabId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TabId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for TabId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

/// Current time as unix seconds. Kept in the domain crates (instead of a
/// clock dependency) so tests can inject timestamps.
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Errors returned by the domain core. Variants are intentionally coarse:
/// the IPC boundary sanitizes them before they reach the frontend.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("tab not found: {0}")]
    TabNotFound(String),
    #[error("group not found: {0}")]
    GroupNotFound(String),
    #[error("invalid navigation index")]
    InvalidNavigation,
}

pub type CoreResult<T> = Result<T, CoreError>;
