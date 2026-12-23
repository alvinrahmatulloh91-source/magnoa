//! IPC commands — the allowlist between shell frontend and core (PRD 10.4).
//!
//! Every command here is registered in `lib.rs`; anything else is rejected
//! by Tauri before it reaches Rust. Payloads are typed and validated;
//! errors returned to JS are sanitized strings (no paths/URLs/SQL).

use browser_core::resolve_navigation_input;
use privacy_engine::{NavigationDecision, ProtectionLevel};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Position, Size, State};

use crate::state::{AppState, Layout, TabInfo};
use crate::webview::{activate_tab_internal, close_tab_internal, emit_tabs, open_tab_internal};

type CmdResult<T> = Result<T, String>;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TabOpenArgs {
    pub url: Option<String>,
    #[serde(default)]
    pub private: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TabIdArgs {
    pub tab_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavGoArgs {
    pub tab_id: Option<String>,
    pub input: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutArgs {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkAddArgs {
    pub url: String,
    pub title: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkDeleteArgs {
    pub id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryListArgs {
    pub limit: Option<i64>,
    pub query: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClearHistoryArgs {
    pub before_unix: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingArgs {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SitePolicyArgs {
    pub origin: String,
    pub level: String,
}

#[derive(Debug, Serialize)]
pub struct PrivacyStats {
    pub total_blocked: u64,
    pub https_upgrades: u64,
    pub blocked_per_site: std::collections::HashMap<String, u64>,
    pub site_policies: Vec<(String, String)>,
    pub filter_domains: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRespondArgs {
    pub origin: String,
    pub kind: String,
    pub allow: bool,
    #[serde(default)]
    pub remember: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRevokeArgs {
    pub origin: String,
    pub kind: String,
}

#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub profile_dir: String,
    pub downloads_dir: String,
    pub tabs: usize,
    pub uptime_secs: u64,
}

fn active_tab_id(state: &AppState, requested: &Option<String>) -> Result<String, String> {
    if let Some(id) = requested {
        return Ok(id.clone());
    }
    state
        .manager
        .lock()
        .map_err(|_| "lock poisoned")?
        .active_id()
        .map(|id| id.to_string())
        .ok_or_else(|| "no active tab".to_string())
}

fn with_webview<T>(
    state: &AppState,
    tab_id: &str,
    f: impl FnOnce(&tauri::Webview) -> CmdResult<T>,
) -> CmdResult<T> {
    let map = state.webviews.lock().map_err(|_| "lock poisoned")?;
    let wv = map
        .get(tab_id)
        .ok_or_else(|| "tab has no live webview (suspended or crashed)".to_string())?;
    f(wv)
}

#[tauri::command]
pub async fn tab_open(
    app: AppHandle,
    state: State<'_, AppState>,
    args: TabOpenArgs,
) -> CmdResult<TabInfo> {
    let url = args.url.unwrap_or_default();
    open_tab_internal(&app, &state, &url, args.private)
}

#[tauri::command]
pub async fn tab_close(
    app: AppHandle,
    state: State<'_, AppState>,
    args: TabIdArgs,
) -> CmdResult<()> {
    close_tab_internal(&app, &state, &args.tab_id)
}

#[tauri::command]
pub async fn tab_activate(
    app: AppHandle,
    state: State<'_, AppState>,
    args: TabIdArgs,
) -> CmdResult<()> {
    activate_tab_internal(&app, &state, &args.tab_id)
}

#[tauri::command]
pub async fn tab_list(state: State<'_, AppState>) -> CmdResult<Vec<TabInfo>> {
    let manager = state.manager.lock().map_err(|_| "lock poisoned")?;
    Ok(TabInfo::from_manager(&manager))
}

#[tauri::command]
pub async fn tab_layout(state: State<'_, AppState>, args: LayoutArgs) -> CmdResult<()> {
    if args.width < 1.0 || args.height < 1.0 || !args.x.is_finite() || !args.y.is_finite() {
        return Err("invalid layout".into());
    }
    *state.layout.lock().map_err(|_| "lock poisoned")? = Layout {
        x: args.x,
        y: args.y,
        width: args.width,
        height: args.height,
    };
    // Re-apply immediately to the active webview.
    let active = {
        let m = state.manager.lock().map_err(|_| "lock poisoned")?;
        m.active_id().map(|id| id.to_string())
    };
    if let Some(active) = active {
        let layout = state.layout.lock().map(|g| g.clone()).unwrap_or_default();
        let _ = with_webview(&state, &active, |wv| {
            let _ = wv.set_position(Position::Logical(LogicalPosition::new(layout.x, layout.y)));
            let _ = wv.set_size(Size::Logical(LogicalSize::new(layout.width, layout.height)));
            Ok(())
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn tab_pin(state: State<'_, AppState>, args: TabIdArgs, pinned: bool) -> CmdResult<()> {
    let id = args.tab_id.parse().map_err(|_| "invalid tab id")?;
    let mut manager = state.manager.lock().map_err(|_| "lock poisoned")?;
    manager.set_pinned(id, pinned).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn nav_go(app: AppHandle, state: State<'_, AppState>, args: NavGoArgs) -> CmdResult<()> {
    let tab_id = active_tab_id(&state, &args.tab_id)?;
    let mut resolved = if args.input == "magnoa:home" {
        state.homepage()
    } else {
        resolve_navigation_input(&args.input, &state.search_template())
    };
    if let NavigationDecision::UpgradeHttps(upgraded) = state.privacy.decide_navigation(&resolved) {
        resolved = upgraded;
    }
    if !browser_core::is_allowed_navigation_url(&resolved) {
        return Err("navigation scheme not allowed".into());
    }
    // Ensure a suspended/crashed tab gets a webview first.
    let has = state
        .webviews
        .lock()
        .map(|m| m.contains_key(&tab_id))
        .unwrap_or(false);
    if !has {
        activate_tab_internal(&app, &state, &tab_id)?;
    }
    with_webview(&state, &tab_id, |wv| {
        let url: tauri::Url = resolved.parse().map_err(|_| "invalid url".to_string())?;
        wv.navigate(url).map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub async fn nav_back(state: State<'_, AppState>, args: TabIdArgs) -> CmdResult<()> {
    with_webview(&state, &args.tab_id, |wv| {
        wv.eval("history.back()".to_string())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub async fn nav_forward(state: State<'_, AppState>, args: TabIdArgs) -> CmdResult<()> {
    with_webview(&state, &args.tab_id, |wv| {
        wv.eval("history.forward()".to_string())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub async fn nav_reload(state: State<'_, AppState>, args: TabIdArgs) -> CmdResult<()> {
    if let Ok(id) = args.tab_id.parse::<browser_core::TabId>() {
        if let Ok(mut m) = state.manager.lock() {
            let _ = m.reload(id);
        }
    }
    with_webview(&state, &args.tab_id, |wv| {
        wv.eval("location.reload()".to_string())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub async fn nav_stop(state: State<'_, AppState>, args: TabIdArgs) -> CmdResult<()> {
    with_webview(&state, &args.tab_id, |wv| {
        wv.eval("window.stop()".to_string())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub async fn bookmark_add(state: State<'_, AppState>, args: BookmarkAddArgs) -> CmdResult<i64> {
    if args.url.trim().is_empty() {
        return Err("url is required".into());
    }
    if !browser_core::is_allowed_navigation_url(args.url.trim())
        || args
            .url
            .trim_start()
            .to_ascii_lowercase()
            .starts_with("about:")
    {
        return Err("only http/https pages can be bookmarked".into());
    }
    state
        .db
        .add_bookmark(
            &args.url,
            args.title.as_deref().unwrap_or(""),
            "",
            browser_core::now_unix(),
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn bookmark_list(state: State<'_, AppState>) -> CmdResult<Vec<storage_engine::Bookmark>> {
    state.db.list_bookmarks().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn bookmark_delete(
    state: State<'_, AppState>,
    args: BookmarkDeleteArgs,
) -> CmdResult<bool> {
    state.db.delete_bookmark(args.id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn history_list(
    state: State<'_, AppState>,
    args: HistoryListArgs,
) -> CmdResult<Vec<storage_engine::HistoryEntry>> {
    let limit = args.limit.unwrap_or(200).clamp(1, 1000);
    state
        .db
        .list_history(limit, args.query.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn history_clear(
    state: State<'_, AppState>,
    args: Option<ClearHistoryArgs>,
) -> CmdResult<usize> {
    let before = args.and_then(|a| a.before_unix);
    state.db.clear_history(before).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn downloads_list(
    state: State<'_, AppState>,
) -> CmdResult<Vec<storage_engine::DownloadRecord>> {
    state.db.list_downloads().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_pause() -> CmdResult<()> {
    // Wry/Tauri exposes download start/finish events, not pause/resume.
    // Returning an honest error beats a fake state toggle (see
    // KNOWN_LIMITATIONS.md).
    Err("pause_resume_unsupported_by_engine".into())
}

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> CmdResult<Vec<(String, String)>> {
    state.db.all_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn settings_set(
    app: AppHandle,
    state: State<'_, AppState>,
    args: SettingArgs,
) -> CmdResult<()> {
    match args.key.as_str() {
        "search_engine" | "homepage" | "theme" | "suspend_timeout_secs" => {}
        other => return Err(format!("unknown setting key: {other}")),
    }
    state
        .db
        .set_setting(&args.key, &args.value)
        .map_err(|e| e.to_string())?;
    if let Ok(mut m) = state.settings.lock() {
        m.insert(args.key, args.value);
    }
    let _ = &app;
    Ok(())
}

#[tauri::command]
pub async fn privacy_stats(state: State<'_, AppState>) -> CmdResult<PrivacyStats> {
    let s = state.privacy.stats();
    let policies = state.db.list_site_policies().map_err(|e| e.to_string())?;
    Ok(PrivacyStats {
        total_blocked: s.total_blocked,
        https_upgrades: s.https_upgrades,
        blocked_per_site: s.blocked_per_site,
        site_policies: policies,
        filter_domains: state.privacy.filter().len(),
    })
}

#[tauri::command]
pub async fn privacy_site_policy_set(
    state: State<'_, AppState>,
    args: SitePolicyArgs,
) -> CmdResult<()> {
    let level = ProtectionLevel::parse(&args.level)
        .ok_or_else(|| "level must be strict|standard|permissive".to_string())?;
    if args.origin.trim().is_empty() {
        return Err("origin is required".into());
    }
    state.privacy.set_site_level(&args.origin, level);
    state
        .db
        .set_site_policy(&args.origin, level.as_str(), browser_core::now_unix())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn permission_list(
    state: State<'_, AppState>,
) -> CmdResult<Vec<storage_engine::PermissionGrant>> {
    state.db.list_permissions().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn permission_respond(
    state: State<'_, AppState>,
    args: PermissionRespondArgs,
) -> CmdResult<()> {
    if args.origin.trim().is_empty() {
        return Err("origin is required".into());
    }
    let kind = security_engine::PermissionKind::parse(&args.kind)
        .ok_or_else(|| "unknown permission kind".to_string())?;
    {
        let mut policy = state.permissions.lock().map_err(|_| "lock poisoned")?;
        policy.respond(&args.origin, kind, args.allow, args.remember);
    }
    if args.remember {
        state
            .db
            .set_permission(
                &args.origin,
                &args.kind,
                args.allow,
                browser_core::now_unix(),
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn permission_revoke(
    state: State<'_, AppState>,
    args: PermissionRevokeArgs,
) -> CmdResult<bool> {
    if let Some(kind) = security_engine::PermissionKind::parse(&args.kind) {
        if let Ok(mut p) = state.permissions.lock() {
            p.revoke(&args.origin, kind);
        }
    }
    state
        .db
        .delete_permission(&args.origin, &args.kind)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn devtools_open(state: State<'_, AppState>, args: TabIdArgs) -> CmdResult<()> {
    with_webview(&state, &args.tab_id, |wv| {
        #[cfg(debug_assertions)]
        {
            wv.open_devtools();
            Ok(())
        }
        #[cfg(not(debug_assertions))]
        {
            let _ = wv;
            Err("devtools_not_enabled_in_release_build".to_string())
        }
    })
}

#[tauri::command]
pub async fn app_info(state: State<'_, AppState>) -> CmdResult<AppInfo> {
    let tabs = state.manager.lock().map(|m| m.tabs().len()).unwrap_or(0);
    Ok(AppInfo {
        name: "Magnoa".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        profile_dir: state
            .db
            .path()
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        downloads_dir: state.downloads_dir.to_string_lossy().to_string(),
        tabs,
        uptime_secs: state.started_at.elapsed().as_secs(),
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsLookupArgs {
    pub host: String,
    #[serde(default)]
    pub record_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonPrettyArgs {
    pub body: String,
}

#[tauri::command]
pub async fn dev_dns_lookup(args: DnsLookupArgs) -> CmdResult<Vec<String>> {
    let record_type = args.record_type.unwrap_or_else(|| "A".to_string());
    developer_tools::dns_lookup(&args.host, &record_type).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn dev_json_pretty(args: JsonPrettyArgs) -> CmdResult<String> {
    developer_tools::pretty_json(&args.body, 200_000).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tabs_changed(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    emit_tabs(&app, &state);
    Ok(())
}
