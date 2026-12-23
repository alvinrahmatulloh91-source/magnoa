//! Magnoa Tauri host: composition root.
//!
//! Startup order follows PRD 10.6: configuration and privacy services are
//! ready before the first content webview is created (webviews are only
//! created in `setup`, after state is fully built).

mod commands;
mod state;
mod webview;

use std::sync::{Arc, Mutex};

use browser_core::{now_unix, SessionSnapshot, TabManager};
use privacy_engine::{ProtectionLevel, TrackerFilter};
use security_engine::PermissionPolicy;
use state::{downloads_dir, profile_dir, AppState, BUILTIN_TRACKER_DOMAINS, PROFILE_ID};

pub fn run() {
    // Validation finding (v0.1.1, real KDE/Wayland): on systems where GBM
    // EGL display creation fails, WebKitGTK web processes abort and every
    // webview stays blank. Disabling the DMABUF renderer avoids that
    // failure mode; users can still override by setting the env var
    // themselves before launch. See docs/validation/DESKTOP_VALIDATION_REPORT.md.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    init_logging();

    let profile = profile_dir();
    let engine_data_dir = profile.join("engine-data");
    let downloads = downloads_dir();
    for dir in [&profile, &engine_data_dir, &downloads] {
        if let Err(e) = std::fs::create_dir_all(dir) {
            tracing::error!(dir = %dir.display(), error = %e, "failed to create directory");
        }
    }

    let db =
        match storage_engine::Database::open_or_rebuild(profile.join("magnoa.sqlite3"), now_unix())
        {
            Ok(db) => Arc::new(db),
            Err(e) => {
                tracing::error!(error = %e, "failed to open profile database; exiting");
                std::process::exit(1);
            }
        };

    // Settings (persisted KV) + remembered permissions/site policies.
    let mut settings = std::collections::HashMap::new();
    if let Ok(rows) = db.all_settings() {
        settings.extend(rows);
    }
    let mut policy = PermissionPolicy::new();
    if let Ok(grants) = db.list_permissions() {
        policy.load_grants(grants.into_iter().filter_map(|g| {
            security_engine::PermissionKind::parse(&g.kind).map(|k| (g.origin, k, g.allowed))
        }));
    }
    let privacy = privacy_engine::PrivacyEngine::new(TrackerFilter::from_domains(
        BUILTIN_TRACKER_DOMAINS.iter().copied(),
    ));
    if let Ok(policies) = db.list_site_policies() {
        for (origin, level) in policies {
            if let Some(level) = ProtectionLevel::parse(&level) {
                privacy.set_site_level(&origin, level);
            }
        }
    }

    // Session restore: tabs are recorded now; only the active tab gets a
    // webview during setup (PRD 10.6 gradual restore).
    let mut manager = TabManager::new();
    if let Ok(Some(json)) = db.load_session_snapshot(PROFILE_ID) {
        match serde_json::from_str::<SessionSnapshot>(&json) {
            Ok(snapshot) => {
                let n = manager.restore(&snapshot);
                tracing::info!(tabs = n, "session snapshot restored");
            }
            Err(e) => {
                tracing::warn!(error = %e, "stored session snapshot unreadable; starting fresh");
            }
        }
    }

    let state = AppState {
        manager: Arc::new(Mutex::new(manager)),
        privacy,
        permissions: Arc::new(Mutex::new(policy)),
        db,
        webviews: Arc::new(Mutex::new(std::collections::HashMap::new())),
        downloads_by_url: Arc::new(Mutex::new(std::collections::HashMap::new())),
        layout: Arc::new(Mutex::new(Default::default())),
        settings: Arc::new(Mutex::new(settings)),
        profile_id: PROFILE_ID.to_string(),
        engine_data_dir,
        downloads_dir: downloads,
        started_at: std::time::Instant::now(),
    };

    tauri::Builder::default()
        .manage(state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();
            let setup_state = state.clone();

            // Initial tab(s): create the active restored tab, or a fresh
            // homepage tab. Other restored tabs stay suspended (no
            // webview) until activated.
            let shell_only = std::env::var("MAGNOA_VALIDATION_SHELL_ONLY").as_deref() == Ok("1");
            let initial: Option<(String, String, bool)> = {
                let manager = setup_state.manager.lock().map_err(|_| "lock poisoned")?;
                manager
                    .active_tab()
                    .map(|t| (t.id.to_string(), t.url.clone(), t.private))
            };
            if !shell_only {
                match initial {
                    Some((tid, url, private)) => {
                        if let Err(e) = webview::create_tab_webview(
                            &handle,
                            &setup_state,
                            &tid,
                            &url,
                            private,
                            true,
                        ) {
                            tracing::error!(error = %e, "failed to create restored tab webview");
                        }
                    }
                    None => {
                        let homepage = setup_state.homepage();
                        // QA hook (validation milestone): MAGNOA_VALIDATION_PRIVATE=1
                        // makes the first tab ephemeral, for private-browsing audits.
                        let validation_private =
                            std::env::var("MAGNOA_VALIDATION_PRIVATE").as_deref() == Ok("1");
                        if let Err(e) = webview::open_tab_internal(
                            &handle,
                            &setup_state,
                            &homepage,
                            validation_private,
                        ) {
                            tracing::error!(error = %e, "failed to create initial tab");
                        }
                    }
                }
            }
            if !shell_only {
                run_validation_hook(&handle, &setup_state);
            }
            webview::apply_layout(&setup_state);
            webview::emit_tabs(&handle, &setup_state);

            // Background suspension pass (PRD 9.2): idle tabs lose their
            // webviews so memory returns to the OS.
            let task_state = setup_state.clone();
            let task_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                    webview::run_suspension_pass(&task_handle, &task_state);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::tab_open,
            commands::tab_close,
            commands::tab_activate,
            commands::tab_list,
            commands::tab_layout,
            commands::tab_pin,
            commands::nav_go,
            commands::nav_back,
            commands::nav_forward,
            commands::nav_reload,
            commands::nav_stop,
            commands::bookmark_add,
            commands::bookmark_list,
            commands::bookmark_delete,
            commands::history_list,
            commands::history_clear,
            commands::downloads_list,
            commands::download_pause,
            commands::settings_get,
            commands::settings_set,
            commands::privacy_stats,
            commands::privacy_site_policy_set,
            commands::permission_list,
            commands::permission_respond,
            commands::permission_revoke,
            commands::devtools_open,
            commands::dev_dns_lookup,
            commands::dev_json_pretty,
            commands::app_info,
            commands::tabs_changed,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Magnoa");
}

/// QA/benchmark automation hook (Validation & Hardening milestone).
///
/// Off by default; only active when MAGNOA_VALIDATION_* env vars are set
/// (used by tests/benchmark scripts to create N tabs, cycle activation
/// rapidly, and resume a suspended tab without synthetic GUI input,
/// which Wayland does not allow). Never set these in production.
fn run_validation_hook(app: &tauri::AppHandle, state: &AppState) {
    if std::env::var("MAGNOA_VALIDATION_SHELL_ONLY").as_deref() == Ok("1") {
        return;
    }
    let want_tabs: usize = std::env::var("MAGNOA_VALIDATION_TABS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 100);
    if want_tabs > 1 {
        let url = std::env::var("MAGNOA_VALIDATION_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| state.homepage());
        let current = state.manager.lock().map(|m| m.tabs().len()).unwrap_or(0);
        for _ in current..want_tabs {
            if let Err(e) = webview::open_tab_internal(app, state, &url, false) {
                tracing::error!(error = %e, "validation hook: tab open failed");
            }
        }
        tracing::info!(tabs = want_tabs, "validation hook: tabs created");
    }

    let cycles: usize = std::env::var("MAGNOA_VALIDATION_CYCLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if cycles > 0 {
        let app_c = app.clone();
        let state_c = state.clone();
        std::thread::spawn(move || {
            for i in 0..cycles {
                let ids: Vec<String> = state_c
                    .manager
                    .lock()
                    .map(|m| m.tabs().iter().map(|t| t.id.to_string()).collect())
                    .unwrap_or_default();
                if ids.is_empty() {
                    break;
                }
                let target = &ids[i % ids.len()];
                let _ = webview::activate_tab_internal(&app_c, &state_c, target);
                if i % 2 == 0 {
                    let wv = state_c
                        .webviews
                        .lock()
                        .ok()
                        .and_then(|m| m.get(target).cloned());
                    if let Some(wv) = wv {
                        let _ = wv.eval("location.reload()".to_string());
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            tracing::info!(cycles, "validation hook: activation cycles done");
        });
    }

    if let Ok(secs) = std::env::var("MAGNOA_VALIDATION_RESUME_SECS")
        .unwrap_or_default()
        .parse::<u64>()
    {
        if secs > 0 {
            let app_c = app.clone();
            let state_c = state.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(secs));
                let second = state_c
                    .manager
                    .lock()
                    .ok()
                    .and_then(|m| m.tabs().get(1).map(|t| t.id.to_string()));
                if let Some(tid) = second {
                    let _ = webview::activate_tab_internal(&app_c, &state_c, &tid);
                    tracing::info!(secs, "validation hook: suspended tab resumed");
                }
            });
        }
    }
}

fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "magnoa starting");
}
