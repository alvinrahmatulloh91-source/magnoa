use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    now_unix, CoreError, CoreResult, NavHistory, SessionSnapshot, Tab, TabGroup, TabId,
    TabSnapshot, TabStatus,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GroupId(pub Uuid);

impl GroupId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for GroupId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for GroupId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkspaceId(pub Uuid);

impl WorkspaceId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for WorkspaceId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for WorkspaceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// In-memory tab/window/workspace domain state.
///
/// Invariants:
/// - tab order in `tabs` IS the display order;
/// - at most one tab is [`TabStatus::Active`] at a time per manager
///   (the host mirrors this by showing exactly one content webview);
/// - private tabs never enter a [`SessionSnapshot`].
#[derive(Debug, Default)]
pub struct TabManager {
    tabs: Vec<Tab>,
    groups: Vec<TabGroup>,
    active_id: Option<TabId>,
}

impl TabManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_tab(&mut self, profile_id: &str, url: &str, private: bool) -> Tab {
        self.create_tab_at(profile_id, url, private, None, now_unix())
    }

    pub fn create_tab_at(
        &mut self,
        profile_id: &str,
        url: &str,
        private: bool,
        workspace_id: Option<WorkspaceId>,
        now: i64,
    ) -> Tab {
        let mut tab = Tab::new(profile_id.to_string(), url.to_string(), private, now);
        tab.workspace_id = workspace_id;
        tab.status = TabStatus::Creating;
        self.tabs.push(tab.clone());
        self.active_id = Some(tab.id);
        tab
    }

    /// Close a tab. Returns the closed tab so the host can destroy its
    /// webview. Activates the nearest neighbour if the closed tab was active.
    pub fn close_tab(&mut self, id: TabId) -> CoreResult<Tab> {
        let pos = self
            .tabs
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        let mut closed = self.tabs.remove(pos);
        closed.status = TabStatus::Destroyed;
        if self.active_id == Some(id) {
            self.active_id = self
                .tabs
                .get(pos)
                .or_else(|| self.tabs.last())
                .map(|t| t.id);
            if let Some(active) = self.active_id {
                self.touch(active);
            }
        }
        Ok(closed)
    }

    pub fn activate(&mut self, id: TabId) -> CoreResult<()> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        tab.last_active_at = now_unix();
        if tab.status == TabStatus::Suspended || tab.status == TabStatus::Crashed {
            tab.status = TabStatus::Creating;
        } else if tab.status == TabStatus::Active {
            // stays active
        }
        self.active_id = Some(id);
        Ok(())
    }

    fn touch(&mut self, id: TabId) {
        if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
            t.last_active_at = now_unix();
        }
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn groups(&self) -> &[TabGroup] {
        &self.groups
    }

    pub fn active_id(&self) -> Option<TabId> {
        self.active_id
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_id
            .and_then(|id| self.tabs.iter().find(|t| t.id == id))
    }

    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn move_tab(&mut self, id: TabId, to_index: usize) -> CoreResult<()> {
        let from = self
            .tabs
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        let tab = self.tabs.remove(from);
        let to = to_index.min(self.tabs.len());
        self.tabs.insert(to, tab);
        Ok(())
    }

    pub fn set_pinned(&mut self, id: TabId, pinned: bool) -> CoreResult<()> {
        let tab = self
            .get_mut(id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        tab.pinned = pinned;
        Ok(())
    }

    pub fn create_group(&mut self, name: &str, color: &str) -> TabGroup {
        let group = TabGroup {
            id: GroupId::new(),
            name: name.to_string(),
            color: color.to_string(),
            collapsed: false,
        };
        self.groups.push(group.clone());
        group
    }

    pub fn assign_group(&mut self, tab_id: TabId, group_id: Option<GroupId>) -> CoreResult<()> {
        if let Some(gid) = group_id {
            if !self.groups.iter().any(|g| g.id == gid) {
                return Err(CoreError::GroupNotFound(gid.to_string()));
            }
        }
        let tab = self
            .get_mut(tab_id)
            .ok_or_else(|| CoreError::TabNotFound(tab_id.to_string()))?;
        tab.group_id = group_id;
        Ok(())
    }

    /// Record a committed navigation (URL + derived history entry).
    pub fn commit_navigation(&mut self, id: TabId, url: &str) -> CoreResult<()> {
        let tab = self
            .get_mut(id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        if tab.url != url {
            tab.url = url.to_string();
            tab.history.push(url);
        }
        if tab.status == TabStatus::Creating {
            tab.status = TabStatus::Active;
        }
        Ok(())
    }

    pub fn set_title(&mut self, id: TabId, title: &str) {
        if let Some(tab) = self.get_mut(id) {
            tab.title = title.to_string();
        }
    }

    pub fn mark_ready(&mut self, id: TabId) {
        if let Some(tab) = self.get_mut(id) {
            if tab.status == TabStatus::Creating {
                tab.status = TabStatus::Active;
            }
        }
    }

    /// Mark a tab crashed (engine died). The manager and other tabs stay alive.
    pub fn mark_crashed(&mut self, id: TabId) {
        if let Some(tab) = self.get_mut(id) {
            tab.status = TabStatus::Crashed;
        }
    }

    /// Reload clears the crashed state back to Creating.
    pub fn reload(&mut self, id: TabId) -> CoreResult<()> {
        let tab = self
            .get_mut(id)
            .ok_or_else(|| CoreError::TabNotFound(id.to_string()))?;
        if tab.status == TabStatus::Crashed || tab.status == TabStatus::Suspended {
            tab.status = TabStatus::Creating;
        }
        Ok(())
    }

    /// Tabs eligible for suspension: not active, not pinned, not already
    /// suspended/crashed, and idle longer than `idle_timeout_secs`.
    /// The host destroys their webviews after calling [`Self::mark_suspended`]
    /// via this list (memory-aware management, PRD 9.2).
    pub fn suspension_candidates(&self, now: i64, idle_timeout_secs: i64) -> Vec<TabId> {
        self.tabs
            .iter()
            .filter(|t| {
                Some(t.id) != self.active_id
                    && !t.pinned
                    && matches!(t.status, TabStatus::Active | TabStatus::Creating)
                    && now - t.last_active_at >= idle_timeout_secs
            })
            .map(|t| t.id)
            .collect()
    }

    pub fn mark_suspended(&mut self, id: TabId) {
        if let Some(tab) = self.get_mut(id) {
            if tab.status != TabStatus::Destroyed {
                tab.status = TabStatus::Suspended;
            }
        }
    }

    /// Build the persistable snapshot. Private tabs are excluded — this is
    /// a hard privacy invariant, covered by tests.
    pub fn snapshot(&self, profile_id: &str) -> SessionSnapshot {
        let mut snap = SessionSnapshot::new(profile_id.to_string(), now_unix());
        snap.groups = self.groups.clone();
        for tab in &self.tabs {
            if tab.private {
                continue;
            }
            let mut history = NavHistory::new();
            if !tab.url.is_empty() {
                history.push(&tab.url);
            }
            snap.tabs.push(TabSnapshot {
                id: tab.id,
                url: tab.url.clone(),
                title: tab.title.clone(),
                pinned: tab.pinned,
                group_id: tab.group_id,
                workspace_id: tab.workspace_id,
            });
            let _ = history; // per-tab nav history is intentionally not persisted in v1
        }
        snap.active_tab_id = self
            .active_id
            .filter(|id| self.tabs.iter().any(|t| t.id == *id && !t.private));
        snap
    }

    /// Restore tabs from a snapshot. The previously-active tab is created
    /// ready-to-show; every other tab starts Suspended (no webview is
    /// created until activation), which bounds startup cost (PRD 10.6).
    pub fn restore(&mut self, snapshot: &SessionSnapshot) -> usize {
        self.groups = snapshot.groups.clone();
        let now = now_unix();
        let mut restored = 0;
        for snap_tab in &snapshot.tabs {
            let mut tab = Tab::new(
                snapshot.profile_id.clone(),
                snap_tab.url.clone(),
                false,
                now,
            );
            tab.id = snap_tab.id;
            tab.title = snap_tab.title.clone();
            tab.pinned = snap_tab.pinned;
            tab.group_id = snap_tab.group_id;
            tab.workspace_id = snap_tab.workspace_id;
            tab.status = if Some(snap_tab.id) == snapshot.active_tab_id {
                TabStatus::Creating
            } else {
                TabStatus::Suspended
            };
            self.tabs.push(tab);
            restored += 1;
        }
        self.active_id = snapshot.active_tab_id;
        restored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mgr_with_tabs(n: usize) -> TabManager {
        let mut m = TabManager::new();
        for i in 0..n {
            m.create_tab_at(
                "default",
                &format!("https://example{i}.com"),
                false,
                None,
                1_000 + i as i64,
            );
        }
        m
    }

    #[test]
    fn create_activates_last_tab() {
        let m = mgr_with_tabs(3);
        assert_eq!(m.tabs().len(), 3);
        assert_eq!(m.active_id(), Some(m.tabs()[2].id));
    }

    #[test]
    fn close_active_activates_neighbor() {
        let mut m = mgr_with_tabs(3);
        let active = m.active_id().unwrap();
        let closed = m.close_tab(active).unwrap();
        assert_eq!(closed.status, TabStatus::Destroyed);
        assert_eq!(m.tabs().len(), 2);
        assert!(m.active_id().is_some());
    }

    #[test]
    fn close_unknown_tab_errors() {
        let mut m = TabManager::new();
        assert!(matches!(
            m.close_tab(TabId::new()),
            Err(CoreError::TabNotFound(_))
        ));
    }

    #[test]
    fn move_tab_reorders() {
        let mut m = mgr_with_tabs(3);
        let first = m.tabs()[0].id;
        m.move_tab(first, 2).unwrap();
        assert_eq!(m.tabs()[2].id, first);
    }

    #[test]
    fn snapshot_excludes_private_tabs() {
        let mut m = TabManager::new();
        m.create_tab("default", "https://public.example", false);
        m.create_tab("default", "https://secret.example", true);
        let snap = m.snapshot("default");
        assert_eq!(snap.tabs.len(), 1);
        assert_eq!(snap.tabs[0].url, "https://public.example");
    }

    #[test]
    fn restore_starts_only_active_tab_ready() {
        let m = mgr_with_tabs(3);
        let active = m.active_id().unwrap();
        let snap = m.snapshot("default");
        let mut m2 = TabManager::new();
        assert_eq!(m2.restore(&snap), 3);
        for t in m2.tabs() {
            if t.id == active {
                assert_eq!(t.status, TabStatus::Creating);
            } else {
                assert_eq!(t.status, TabStatus::Suspended);
            }
        }
    }

    #[test]
    fn suspension_skips_active_and_pinned() {
        let mut m = mgr_with_tabs(3);
        let pinned = m.tabs()[0].id;
        m.set_pinned(pinned, true).unwrap();
        let cands = m.suspension_candidates(100_000, 60);
        assert!(!cands.contains(&pinned));
        assert!(!cands.contains(&m.active_id().unwrap()));
        assert_eq!(cands.len(), 1);
    }

    #[test]
    fn crash_and_reload_cycle() {
        let mut m = mgr_with_tabs(1);
        let id = m.tabs()[0].id;
        m.mark_crashed(id);
        assert_eq!(m.get(id).unwrap().status, TabStatus::Crashed);
        m.reload(id).unwrap();
        assert_eq!(m.get(id).unwrap().status, TabStatus::Creating);
    }

    #[test]
    fn nav_history_back_forward_via_commit_preserves_forward_stack() {
        // Regression (hardening F6): engine Back triggers a page-load
        // commit for the previous URL; that must move the index, not
        // truncate the forward entry.
        let mut m = mgr_with_tabs(1);
        let id = m.tabs()[0].id;
        m.commit_navigation(id, "https://a.example").unwrap();
        m.commit_navigation(id, "https://b.example").unwrap();
        m.commit_navigation(id, "https://a.example").unwrap(); // engine Back
        let tab = m.get(id).unwrap();
        assert!(
            tab.history.can_go_forward(),
            "forward entry must survive Back"
        );
        m.commit_navigation(id, "https://b.example").unwrap(); // engine Forward
        let tab = m.get(id).unwrap();
        assert_eq!(tab.history.current(), Some("https://b.example"));
        assert!(tab.history.can_go_back());
    }

    #[test]
    fn nav_history_back_forward() {
        let mut m = mgr_with_tabs(1);
        let id = m.tabs()[0].id;
        m.commit_navigation(id, "https://a.example").unwrap();
        m.commit_navigation(id, "https://b.example").unwrap();
        let tab = m.get_mut(id).unwrap();
        assert!(tab.history.can_go_back());
        assert_eq!(tab.history.back(), Some("https://a.example"));
        assert_eq!(tab.history.forward(), Some("https://b.example"));
    }

    #[test]
    fn groups_assign_and_validate() {
        let mut m = mgr_with_tabs(1);
        let g = m.create_group("Research", "blue");
        let id = m.tabs()[0].id;
        m.assign_group(id, Some(g.id)).unwrap();
        assert_eq!(m.get(id).unwrap().group_id, Some(g.id));
        assert!(m.assign_group(id, Some(GroupId::new())).is_err());
    }
}
