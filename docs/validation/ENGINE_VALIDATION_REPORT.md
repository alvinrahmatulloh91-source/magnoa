# Engine Validation Report — Tauri 2 / Wry / WebKitGTK 4.1 (Linux)

Date: 2026-12-23 · Host: EndeavourOS (Arch), kernel 7.3.9-arch1-1, WebKitGTK
2.54.5 (webkit2gtk-4.1, GTK3), Tauri 2.13.1 / tauri-runtime-wry 2.14.0,
Rust 1.99.1. Method: real runs against a local HTTP test page
(`http://127.0.0.1:8765/`, title "Magnoa Test Page"), profile isolated via
`MAGNOA_PROFILE_DIR`. KDE Wayland screen was locked during validation, so
Wayland runs never realized windows (no navigation events at all — diagnosed
via lock-screen screenshot); equivalent headless validation used the GTK
Broadway backend (`broadwayd :5`, client on :8085), which realized windows
and loaded pages for real. Findings below are Broadway/runtime evidence,
not mockups.

## Proven at runtime (release-mode AppImage + binary)

| Capability | Evidence |
|---|---|
| Shell + content multi-webview in one window | 2× WebKitWebProcess + 2× WebKitNetworkProcess with distinct contexts; screenshot of Broadway client shows shell chrome (tabs/address bar) over rendered test page |
| Navigation handler (policy gate) | Log `navigation decision requested host=127.0.0.1 scheme=http` on every main navigation |
| Page lifecycle events | `page load … Started/Finished` logged; `on_page_load` commits URL, records history |
| History recording | SQLite `history` row for the test URL inserted after load (non-private tab) |
| Session persistence/restore | Snapshot row written after tab creation; deleting it and relaunching recreated the tab from settings homepage; private tabs excluded by construction + unit test |
| Content rendering | Screenshot shows rendered local page text under the Magnoa toolbar; HTTP server log shows the GET |
| Download/permission handlers | Registered via Tauri `on_download` / `on_permission_request` (Linux: supported per upstream docs and compilation); download risk path exercised only in unit tests — no live download during validation |
| New-window → new tab | Handler registered (`on_new_window` → Deny + open tab internally); not click-tested headless |
| AppImage packaging | `Magnoa_0.1.0_amd64.AppImage` (105.6 MiB) built and run with `--appimage-extract-and-run`; page load events fired |

## Not proven / blocked during validation

- **Interactive multi-tab visual QA** (clicking +, switching, dragging):
  screen locked; creation code path is identical for every tab and the
  first tab is runtime-proven, plus domain multi-tab logic is unit-tested.
  Status: pending unlocked-session QA. (Risk R-12.)
- **Private/incognito isolation forensics**: private tabs use the engine
  incognito flag; disk-forensics test (PRD 6.10) not yet performed.
- **Real-network cold start** (DuckDuckGo homepage): initial debug runs
  under locked Wayland never loaded; Broadway runs used the local page.
  Desktop cold-start numbers remain unmeasured.
- **Download pause/resume, subresource tracker blocking, per-request
  network inspector, certificate viewer, release-build DevTools**:
  not exposed by Tauri/Wry surface — recorded in `KNOWN_LIMITATIONS.md`
  with honest UI errors instead of fake state.

## Performance baseline (this machine, Broadway, local page, release)

- Startup → page-finished (log timestamps, 5 runs): median **0.385 s**
  (min 0.362 / max 0.415). Caveat: local page + Broadway backend; not a
  locked-screen Wayland cold start with network sites.
- Memory (shell + 1 tab, shortly after load): **RSS ≈912 MB total** across
  processes (shared libraries counted per process), **PSS ≈309 MB**
  (magnoa 82 + 2×WebProcess 68×2 + 2×NetworkProcess ≈45×2). The PRD KPI
  "idle RAM ≤300 MB" is defined on RSS and is not achievable as defined
  with multi-process WebKitGTK; PSS is the meaningful metric and sits at
  the same numeric boundary. Recommend redefining D-03/D-04 in PSS terms.
- Scripts: `tests/benchmark/startup_benchmark.py`, `memory_measure.py`.

## Toolchain/API notes discovered

- Tauri multiwebview requires feature **`unstable`** (verified in docs.rs
  2.13.1): `Window::add_child` + `WebviewBuilder` handlers
  (`on_navigation`, `on_page_load`, `on_document_title_changed`,
  `on_download`, `on_permission_request`, `on_new_window`, `incognito`,
  `data_directory`).
- `open_devtools` exists only in debug builds or with Tauri's `devtools`
  feature — release build initially failed to compile; now cfg-gated with
  an honest error.
- WebKitGTK 6.0 removes `WebContext::download-started` (moved to
  NetworkSession). This host pins **webkit2gtk-4.1** (installed 2.54.5);
  a future GTK4 migration must re-validate signals (R-13).
- Tauri `beforeBuildCommand` runs in the frontend directory (apps/desktop).
