# Security Hardening Report — v0.1.1 (Priority B)

Scope: code audit of every persistence/decision path + runtime audits
(private browsing, downloads, logs). Method: source inspection of
`crates/*` and the Tauri host, plus live runs against local test pages
with fresh profiles. No claim below exceeds its evidence.

## Findings and dispositions

| ID | Severity | Finding | Disposition |
|---|---|---|---|
| F1 | **High** (functional-security) | On GBM-failing systems every webview stayed blank (Wayland desktop validation). Blank-window failure also masks all other UI guarantees. | Fixed: default `WEBKIT_DISABLE_DMABUF_RENDERER=1` (user env wins) in `run()`. Runtime-verified rendering. |
| F2 | Medium | `create_tab_webview` logged the **full URL** of every new tab to stderr — violates PRD 10.8 log policy if logs are shared. | Fixed: host-only logging. Runtime audit: 0 full-URL log lines in regular+private runs. |
| F3 | Medium | Downloads started from private tabs were persisted (URL, filename, path) in the downloads DB — browsing data from an ephemeral session reaching disk. | Fixed: private-origin downloads skip DB/emit entirely (file still saved by explicit user navigation). Runtime audit: private download → 0 DB rows; regular → row present. |
| F4 | Medium | `bookmark_add` accepted any scheme (e.g. `javascript:`) that later becomes a clickable navigation; custom search templates could resolve to non-web schemes. | Fixed: `is_allowed_navigation_url` guard (http/https/about) in `bookmark_add` and `nav_go`, with unit tests. |
| F5 | Low | `permission_respond` accepted an empty origin, allowing grants stored under `""`. | Fixed: empty origin rejected. |
| F6 | Low (correctness) | Engine Back/Forward page-load commits truncated the in-memory forward history in `NavHistory`. | Fixed: neighbour-match moves index; regression unit test added. |
| F7 | Low (stability) | Rapid activate/open could race duplicate webview creation for one label. | Fixed: duplicate-create guard in `create_tab_webview`. |
| F8 | Low | `close_tab_internal` silently activated a random id on parse failure. | Fixed: explicit `if let Ok` activation. |
| F9 | Info | Plain `cargo build --release` yields a dev-mode binary (shell from Vite) — documented in BUILD.md; canonical standalone build is the Tauri CLI. | Documented; AppImage verified standalone. |

All fixes keep existing conventions (no architecture rewrite, no new
dependencies). Regression coverage: 44 workspace tests pass (2 new:
scheme guard, back/forward commit preservation).

## Area review (verified state)

- **Private browsing**: runtime audit passed (see
  `PRIVATE_BROWSING_AUDIT.md`): no history, no snapshot tab, no
  localStorage/cookie artifacts in the profile, no log URLs. Residual
  caveats there apply (engine incognito trust, in-memory only tests).
- **Cookies/site storage**: engine-owned per profile in
  `<profile>/engine-data` (separate from app SQLite). Regular-session
  localStorage marker was found there (control test), proving the
  detection method. Cookie *policy* enforcement at engine level is
  modeled in `privacy-engine` but subresource/cookie interception needs
  the platform filter discussed below.
- **History/session persistence**: only non-private http/https loads
  recorded; snapshots exclude private tabs structurally (unit + runtime).
  Session DB corruption path (`open_or_rebuild`) exists; not fault-injected
  this milestone (tracked as future chaos test).
- **Logs**: host-only (F2), stderr only, no bodies/headers. The
  page-load/navigation logs emit host + scheme + event kind only.
- **Downloads**: sanitized filenames, risk classification persisted,
  never auto-executed; dangerous types download with a recorded warning
  (browser-standard behavior; opening remains the user's action).
  Private-origin URLs no longer persisted (F3).
- **Permission defaults**: deny-by-default at policy and handler level;
  stored grants revocable; runtime click-through of a real site prompt
  remains manual QA (desktop report checklist).
- **Navigation security**: HTTPS upgrade + tracker-domain block at
  navigation level; scheme guard F4. TLS validation itself is the
  engine's (WebKitGTK), not reimplemented.

## Tracker blocking: subresource feasibility (evaluated, not implemented)

Question: can we block subresource requests (scripts/images/trackers
embedded in allowed pages), not just navigations?

Evidence from pinned sources (tauri 2.13.1 / wry local registry):
1. Tauri's `on_web_resource_request` is documented in-source as
   *"currently only implemented for the `tauri` URI protocol"* and not
   executed for external URLs. It cannot filter web subresources.
2. Raw Wry exposes `WebViewExtUnix::webview() -> webkit2gtk::WebView`,
   from which `UserContentManager`/content-filter stores are reachable —
   but Tauri's `Webview` type does not expose that handle.
3. A hybrid (raw-Wry content webviews inside Tauri's GTK window) or a
   full raw-Wry content layer is therefore required — an integration
   spike, not a hardening tweak. Risks: doubleruntime/window ownership,
   Linux-only widget access, Windows/macOS divergence.

**Disposition:** do not introduce an unverified filter. Recommended next
step (separate spike milestone): prototype raw-Wry content webview in a
branch, attach a WebKit content filter built from the existing tracker
list, measure breakage against the future Compatibility Suite (D-01),
and decide keep/reject with data. Until then, claiming "tracker
blocking" means navigation-level blocking plus HTTPS upgrade — UI copy
and docs say exactly that.

## Residual risks (tracked, not hidden)

- Engine sandbox/site-isolation strength is inherited from WebKitGTK
  un-audited (KNOWN_LIMITATIONS).
- Release signing/update verification not implemented; unsigned builds
  only (no signed-update claims anywhere).
- Dependency audit is CI-only so far (workflow added; first CI run on a
  remote is outside this environment — locally `cargo audit` was not
  run because the binary is not installed; commands mirror CI exactly).
- Private-mode memory-resident data (swap, crash dumps, engine bugs)
  is out of the tested envelope; see private audit caveats.
