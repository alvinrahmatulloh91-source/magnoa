//! Content-webview lifecycle: creation with engine handlers (navigation,
//! page load, title, download, permission, new-window), visibility by
//! layout, tab suspension, and the internal tab operations shared by
//! IPC commands and engine callbacks.

use browser_core::{now_unix, resolve_navigation_input};
use privacy_engine::{origin_of, NavigationDecision};
use security_engine::{
    assess_download, sanitize_filename, DownloadRisk, PermissionKind as PolicyKind,
};
use serde::Serialize;
use storage_engine::DownloadRecord;
use tauri::webview::{
    DownloadEvent, NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse,
};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Position, Size, WebviewBuilder,
    WebviewUrl,
};

use crate::state::{tab_id_from_label, tab_label, AppState, TabInfo, SHELL_LABEL};

#[derive(Serialize, Clone)]
pub struct PermissionRequested {
    pub origin: String,
    pub kind: String,
    pub tab_id: String,
}

pub fn emit_tabs(app: &AppHandle, state: &AppState) {
    let infos = {
        let manager = match state.manager.lock() {
            Ok(m) => m,
            Err(_) => return,
        };
        TabInfo::from_manager(&manager)
    };
    let _ = app.emit("magnoa://tabs", infos);
}

pub fn emit_downloads(app: &AppHandle, state: &AppState) {
    if let Ok(list) = state.db.list_downloads() {
        let _ = app.emit("magnoa://downloads", list);
    }
}

fn get_window(app: &AppHandle) -> Result<tauri::Window, String> {
    app.get_window(SHELL_LABEL)
        .ok_or_else(|| "main window not found".to_string())
}

/// Create and register the content webview for a tab. The caller must NOT
/// hold the TabManager lock (navigation/page-load handlers fire during
/// creation on some platforms and need it).
pub fn create_tab_webview(
    app: &AppHandle,
    state: &AppState,
    tab_id: &str,
    url: &str,
    private: bool,
    visible: bool,
) -> Result<(), String> {
    // Rapid activate/open races must not create a duplicate webview for
    // the same label (engine rejects it); the first creation wins.
    if state
        .webviews
        .lock()
        .map(|m| m.contains_key(tab_id))
        .unwrap_or(false)
    {
        return Ok(());
    }
    let window = get_window(app)?;
    let label = tab_label(tab_id);
    let target_url = if url.is_empty() {
        "about:blank".to_string()
    } else {
        url.to_string()
    };
    let parsed: url::Url = target_url
        .parse()
        .unwrap_or_else(|_| url::Url::parse("about:blank").unwrap());

    let state_nav = state.clone();
    let state_load = state.clone();
    let state_title = state.clone();
    let state_dl = state.clone();
    let state_perm = state.clone();
    let state_new = state.clone();
    let app_nav = app.clone();
    let app_load = app.clone();
    let app_title = app.clone();
    let app_dl = app.clone();
    let app_perm = app.clone();
    let app_new = app.clone();
    let tab_id_nav = tab_id.to_string();
    let tab_id_load = tab_id.to_string();
    let tab_id_title = tab_id.to_string();
    let tab_id_new = tab_id.to_string();

    let mut builder = WebviewBuilder::new(label.clone(), WebviewUrl::External(parsed))
        .incognito(private)
        .devtools(cfg!(debug_assertions))
        .on_navigation(move |url: &url::Url| {
            let url_str = url.to_string();
            tracing::info!(
                host = %url.host_str().unwrap_or("non-http"),
                scheme = %url.scheme(),
                "navigation decision requested"
            );
            match state_nav.privacy.decide_navigation(&url_str) {
                NavigationDecision::Allow => true,
                NavigationDecision::BlockTracker => {
                    tracing::info!(%url_str, "blocked tracker navigation");
                    false
                }
                NavigationDecision::UpgradeHttps(upgraded) => {
                    // Block this navigation, then redirect the same webview.
                    let registry = state_nav.webviews.clone();
                    let tid = tab_id_nav.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        let target = registry
                            .lock()
                            .ok()
                            .and_then(|m| m.get(&tid).cloned());
                        if let Some(wv) = target {
                            let script = format!(
                                "location.replace({})",
                                serde_json::to_string(&upgraded).unwrap_or_default()
                            );
                            let _ = wv.eval(script);
                        }
                    });
                    let _ = &app_nav;
                    false
                }
            }
        })
        .on_page_load(move |webview, payload| {
            let Some(tid) = tab_id_from_label(webview.label()) else {
                return;
            };
            let url_str = payload.url().to_string();
            tracing::info!(
                host = %privacy_engine::host_of(&url_str).unwrap_or_else(|| "non-http".to_string()),
                event = ?payload.event(),
                "page load"
            );
            match payload.event() {
                PageLoadEvent::Started => {
                    let Ok(tab_uuid) = tid.parse::<browser_core::TabId>() else {
                        return;
                    };
                    let is_private = {
                        let mut manager = match state_load.manager.lock() {
                            Ok(m) => m,
                            Err(_) => return,
                        };
                        let _ = manager.commit_navigation(tab_uuid, &url_str);
                        manager.get(tab_uuid).map(|t| t.private).unwrap_or(false)
                    };
                    if !is_private && (url_str.starts_with("http://") || url_str.starts_with("https://")) {
                        let _ = state_load.db.add_history(&url_str, "", now_unix());
                    }
                    emit_tabs(&app_load, &state_load);
                }
                PageLoadEvent::Finished => {
                    if let Ok(mut manager) = state_load.manager.lock() {
                        if let Ok(id) = tid.parse::<browser_core::TabId>() {
                            manager.mark_ready(id);
                        }
                    }
                    state_load.persist_snapshot();
                    emit_tabs(&app_load, &state_load);
                }
            }
            let _ = &tab_id_load;
        })
        .on_document_title_changed(move |webview, title| {
            if let Some(tid) = tab_id_from_label(webview.label()) {
                if let Ok(mut manager) = state_title.manager.lock() {
                    if let Ok(id) = tid.parse::<browser_core::TabId>() {
                        manager.set_title(id, &title);
                    }
                }
                emit_tabs(&app_title, &state_title);
            }
            let _ = &tab_id_title;
        })
        .on_download(move |webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                let url_str = url.to_string();
                // Hardening (F3): downloads started from a private tab are
                // saved to disk only at the user's explicit action; their
                // URL must not be persisted into the downloads history.
                let from_private = tab_id_from_label(webview.label())
                    .and_then(|tid| tid.parse::<browser_core::TabId>().ok())
                    .and_then(|id| {
                        state_dl
                            .manager
                            .lock()
                            .ok()
                            .and_then(|m| m.get(id).map(|t| t.private))
                    })
                    .unwrap_or(false);
                if from_private {
                    let raw_name = destination
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .or_else(|| {
                            url.path_segments()
                                .and_then(|mut s| s.next_back())
                                .map(|s| s.to_string())
                        })
                        .unwrap_or_else(|| "download".to_string());
                    *destination =
                        state_dl.downloads_dir.join(sanitize_filename(&raw_name));
                    return true;
                }
                let raw_name = destination
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .or_else(|| {
                        url.path_segments()
                            .and_then(|mut s| s.next_back())
                            .map(|s| s.to_string())
                    })
                    .unwrap_or_else(|| "download".to_string());
                let filename = sanitize_filename(&raw_name);
                let assessment = assess_download(&filename, &url_str);
                let final_path = state_dl.downloads_dir.join(&filename);
                *destination = final_path.clone();
                let id = storage_engine::Database::new_download_id();
                let now = now_unix();
                let rec = DownloadRecord {
                    id: id.clone(),
                    url: url_str.clone(),
                    filename,
                    path: final_path.to_string_lossy().to_string(),
                    status: "active".into(),
                    risk: match assessment.risk {
                        DownloadRisk::Safe => "safe",
                        DownloadRisk::Warning => "warning",
                        DownloadRisk::Dangerous => "dangerous",
                    }
                    .to_string(),
                    reason: assessment.reason.clone(),
                    created_at: now,
                    updated_at: now,
                };
                let _ = state_dl.db.upsert_download(&rec);
                if let Ok(mut map) = state_dl.downloads_by_url.lock() {
                    map.insert(url_str, id);
                }
                if assessment.risk != DownloadRisk::Safe {
                    tracing::warn!(%rec.filename, risk = ?assessment.risk, "download started with warning");
                }
                emit_downloads(&app_dl, &state_dl);
                true
            }
            DownloadEvent::Finished { url, path, success } => {
                let id = state_dl
                    .downloads_by_url
                    .lock()
                    .ok()
                    .and_then(|m| m.get(&url.to_string()).cloned());
                if let Some(id) = id {
                    let path_str: Option<String> =
                        path.as_ref().map(|p| p.to_string_lossy().to_string());
                    let _ = state_dl.db.update_download_status(
                        &id,
                        if success { "completed" } else { "failed" },
                        path_str.as_deref(),
                        now_unix(),
                    );
                }
                emit_downloads(&app_dl, &state_dl);
                true
            }
            _ => true,
        })
        .on_permission_request(move |webview, kind| {
            let policy_kind = match kind {
                PermissionKind::Camera => Some(PolicyKind::Camera),
                PermissionKind::Microphone => Some(PolicyKind::Microphone),
                PermissionKind::Geolocation => Some(PolicyKind::Location),
                PermissionKind::Notifications => Some(PolicyKind::Notifications),
                _ => None,
            };
            let Some(policy_kind) = policy_kind else {
                return PermissionResponse::Deny;
            };
            let origin = webview
                .url()
                .ok()
                .and_then(|u| origin_of(u.as_str()))
                .unwrap_or_default();
            let stored = state_perm
                .permissions
                .lock()
                .ok()
                .map(|p| p.decision(&origin, policy_kind));
            match stored {
                Some(security_engine::PermissionDecision::Allow) => PermissionResponse::Allow,
                Some(security_engine::PermissionDecision::Deny) => PermissionResponse::Deny,
                _ => {
                    // Safe-default flow for v1: deny now, surface a prompt
                    // event; the user grants in Privacy Center/settings and
                    // the site can be retried. (Blocking the GTK main thread
                    // inside this synchronous handler would deadlock the UI.)
                    let _ = app_perm.emit(
                        "magnoa://permission-requested",
                        PermissionRequested {
                            origin: origin.clone(),
                            kind: policy_kind.as_str().to_string(),
                            tab_id: tab_id_from_label(webview.label()).unwrap_or_default(),
                        },
                    );
                    PermissionResponse::Deny
                }
            }
        })
        .on_new_window(move |url, _features| {
            let app_c = app_new.clone();
            let state_c = state_new.clone();
            let source_tab = tab_id_new.clone();
            std::thread::spawn(move || {
                let private = state_c
                    .manager
                    .lock()
                    .ok()
                    .and_then(|m| source_tab.parse::<browser_core::TabId>().ok().and_then(|id| m.get(id).map(|t| t.private)))
                    .unwrap_or(false);
                if let Err(e) = open_tab_internal(&app_c, &state_c, url.as_str(), private) {
                    tracing::warn!(error = %e, "new-window tab open failed");
                }
            });
            NewWindowResponse::Deny
        });

    if !private {
        builder = builder.data_directory(state.engine_data_dir.clone());
    }

    let (pos, size) = if visible {
        let l = state.layout.lock().map(|g| g.clone()).unwrap_or_default();
        (
            LogicalPosition::new(l.x, l.y),
            LogicalSize::new(l.width.max(1.0), l.height.max(1.0)),
        )
    } else {
        (
            LogicalPosition::new(-100000.0, -100000.0),
            LogicalSize::new(1.0, 1.0),
        )
    };

    let webview = window
        .add_child(builder, pos, size)
        .map_err(|e| format!("failed to create webview: {e}"))?;
    // Log host only — never full URLs (PRD 10.8 log policy, hardening F2).
    let created_host = webview
        .url()
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "non-http".to_string());
    tracing::info!(label = %label, host = %created_host, "content webview created");
    if let Ok(mut map) = state.webviews.lock() {
        map.insert(tab_id.to_string(), webview);
    }
    Ok(())
}

/// Position every live webview: active at the reported layout, others
/// parked offscreen. Suspended tabs have no webview at all.
pub fn apply_layout(state: &AppState) {
    let (active_id, layout) = {
        let manager = match state.manager.lock() {
            Ok(m) => m,
            Err(_) => return,
        };
        let layout = state.layout.lock().map(|g| g.clone()).unwrap_or_default();
        (manager.active_id().map(|id| id.to_string()), layout)
    };
    let entries: Vec<(String, tauri::Webview)> = state
        .webviews
        .lock()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default();
    for (tid, wv) in entries {
        if Some(&tid) == active_id.as_ref() {
            let _ = wv.set_position(Position::Logical(LogicalPosition::new(layout.x, layout.y)));
            let _ = wv.set_size(Size::Logical(LogicalSize::new(
                layout.width.max(1.0),
                layout.height.max(1.0),
            )));
        } else {
            let _ = wv.set_position(Position::Logical(LogicalPosition::new(
                -100000.0, -100000.0,
            )));
            let _ = wv.set_size(Size::Logical(LogicalSize::new(1.0, 1.0)));
        }
    }
}

fn destroy_webview(state: &AppState, tab_id: &str) {
    let wv = state
        .webviews
        .lock()
        .ok()
        .and_then(|mut m| m.remove(tab_id));
    if let Some(wv) = wv {
        let _ = wv.close();
    }
}

/// Open a new tab (shared by IPC `tab_open` and window.open handling).
pub fn open_tab_internal(
    app: &AppHandle,
    state: &AppState,
    input_url: &str,
    private: bool,
) -> Result<TabInfo, String> {
    let mut resolved = resolve_navigation_input(input_url, &state.search_template());
    if resolved.is_empty() {
        resolved = state.homepage();
    }
    if let NavigationDecision::UpgradeHttps(upgraded) = state.privacy.decide_navigation(&resolved) {
        resolved = upgraded;
    }
    let tab = {
        let mut manager = state
            .manager
            .lock()
            .map_err(|_| "state lock poisoned".to_string())?;
        manager.create_tab(&state.profile_id, &resolved, private)
    };
    create_tab_webview(app, state, &tab.id.to_string(), &resolved, private, true)?;
    apply_layout(state);
    state.persist_snapshot();
    emit_tabs(app, state);
    let info = {
        let manager = state.manager.lock().map_err(|_| "lock poisoned")?;
        TabInfo::from_manager(&manager)
            .into_iter()
            .find(|t| t.id == tab.id.to_string())
            .ok_or_else(|| "tab disappeared after creation".to_string())?
    };
    Ok(info)
}

pub fn activate_tab_internal(
    app: &AppHandle,
    state: &AppState,
    tab_id: &str,
) -> Result<(), String> {
    let id: browser_core::TabId = tab_id.parse().map_err(|_| "invalid tab id")?;
    let (needs_create, url, private) = {
        let mut manager = state
            .manager
            .lock()
            .map_err(|_| "state lock poisoned".to_string())?;
        manager.activate(id).map_err(|e| e.to_string())?;
        let tab = manager.get(id).ok_or_else(|| "tab not found".to_string())?;
        let needs = !state
            .webviews
            .lock()
            .map(|m| m.contains_key(tab_id))
            .unwrap_or(false);
        (needs, tab.url.clone(), tab.private)
    };
    if needs_create {
        create_tab_webview(app, state, tab_id, &url, private, true)?;
    }
    apply_layout(state);
    state.persist_snapshot();
    emit_tabs(app, state);
    Ok(())
}

pub fn close_tab_internal(app: &AppHandle, state: &AppState, tab_id: &str) -> Result<(), String> {
    let id: browser_core::TabId = tab_id.parse().map_err(|_| "invalid tab id")?;
    let was_active;
    let next_active: Option<(String, String, bool)> = {
        let mut manager = state
            .manager
            .lock()
            .map_err(|_| "state lock poisoned".to_string())?;
        was_active = manager.active_id() == Some(id);
        manager.close_tab(id).map_err(|e| e.to_string())?;
        manager.active_id().and_then(|nid| {
            manager
                .get(nid)
                .map(|t| (nid.to_string(), t.url.clone(), t.private))
        })
    };
    destroy_webview(state, tab_id);
    if was_active {
        if let Some((nid, nurl, nprivate)) = next_active {
            let has = state
                .webviews
                .lock()
                .map(|m| m.contains_key(&nid))
                .unwrap_or(false);
            if !has {
                let _ = create_tab_webview(app, state, &nid, &nurl, nprivate, true);
            }
            if let Ok(mut manager) = state.manager.lock() {
                if let Ok(nid_uuid) = nid.parse::<browser_core::TabId>() {
                    let _ = manager.activate(nid_uuid);
                }
            }
        }
    }
    apply_layout(state);
    state.persist_snapshot();
    emit_tabs(app, state);
    Ok(())
}

/// One suspension pass: destroy webviews of idle non-active tabs and mark
/// them suspended. Returns how many tabs were suspended.
pub fn run_suspension_pass(app: &AppHandle, state: &AppState) -> usize {
    let timeout = state.suspend_timeout_secs();
    let candidates = {
        let manager = match state.manager.lock() {
            Ok(m) => m,
            Err(_) => return 0,
        };
        manager.suspension_candidates(now_unix(), timeout)
    };
    let mut done = 0;
    for id in candidates {
        destroy_webview(state, &id.to_string());
        if let Ok(mut manager) = state.manager.lock() {
            manager.mark_suspended(id);
            done += 1;
        }
    }
    if done > 0 {
        state.persist_snapshot();
        emit_tabs(app, state);
    }
    done
}
