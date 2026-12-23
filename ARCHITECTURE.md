# Architecture (as implemented)

> The approved planning blueprint lives in `docs/planning/`. This file
> describes what is actually built in v0.1.0 and where reality differs.

## Process & layer model

```
React shell (semi-trusted; intent + presentation only)
  ↕  Tauri IPC — typed commands (allowlist in commands.rs), events
Rust host (apps/desktop/src-tauri) — composition + engine wiring
  ├─ browser-core      tabs/groups/workspaces/snapshots (pure)
  ├─ privacy-engine    navigation policy (tracker/HTTPS/cookie levels)
  ├─ security-engine   permissions (default-deny), download risk
  ├─ storage-engine    SQLite per profile (app data only)
  └─ developer-tools   masking/JSON/DNS helpers (pure)
  ↕  EngineAdapter (webview.rs): one Wry/WebKitGTK webview per tab
     via Tauri multiwebview (feature `unstable`)
WebKitGTK 4.1 processes: WebProcess + NetworkProcess per context
```

## How browsing works today

- **Tabs**: `TabManager` owns order/state. Each live tab has one child
  webview positioned over the shell's content rect (`tab_layout` reports
  CSS pixels from the frontend). Inactive tabs park offscreen; suspended
  tabs have their webview **destroyed** (background pass every 30 s,
  default timeout 300 s, configurable) and recreated on activation.
- **Navigation**: address input is resolved in `browser-core`
  (URL vs search), HTTP is upgraded by `privacy-engine` before load, and
  the engine navigation handler enforces tracker blocks + HTTPS upgrades
  for in-page navigations. Page-load events commit URL/title, record
  history (non-private tabs only), and persist the session snapshot.
- **Session**: snapshot (non-private tabs) saved to SQLite on
  open/close/activate/page-load. Startup restores it; only the active
  tab gets a webview immediately, others start suspended (PRD 10.6).
- **Storage**: SQLite (rusqlite, bundled) holds settings, bookmarks,
  history, downloads, permission grants, site policies, snapshots.
  Engine-owned data (cookies/cache/site storage) lives in the engine
  data directory (`<profile>/engine-data`), never in the app DB.
- **Downloads**: engine download events → sanitized filename +
  risk assessment (`security-engine`) → user Downloads folder; records
  in SQLite; files are never auto-executed. Pause/resume: unsupported
  by the Wry/Tauri surface (see KNOWN_LIMITATIONS).
- **Permissions**: engine permission-request handler maps to
  `security-engine` policy. Stored grants allow/deny immediately;
  unknown requests are **denied by default** and surfaced to the user,
  who can grant in the Privacy Center (then reload the site). Blocking
  in the synchronous handler would deadlock GTK, so this is the safe
  v1 flow.
- **Private tabs**: created with the engine incognito flag and excluded
  from snapshots/history. They protect local session data only — not
  anonymity vs network/sites (PRD 6.9).

## Known divergences from the planning blueprint

- Storage uses **rusqlite** instead of SQLx (decision D-13 rationale:
  runtime queries, no compile-time DB, smaller surface; API shaped for
  later migration).
- Tracker blocking currently operates at **navigation level** with a
  built-in domain list; full WebKit content-filter conversion of
  EasyPrivacy (daily signed updates) remains D-05 work.
- Multi-tab runtime was validated primarily through identical
  single-tab runtime paths + domain tests (see validation report);
  interactive multi-tab visual QA needs an unlocked desktop session.

Diagrams and full rationale: `docs/planning/ARCHITECTURE_DESIGN.md`,
`docs/planning/SYSTEM_DIAGRAMS.md`, `docs/planning/TECHNICAL_FEASIBILITY.md`.
