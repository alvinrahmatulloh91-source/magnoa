# Known Limitations (v0.1.1)

## v0.1.5 verification update

The v0.1.4 20-tab hook/cap issue is resolved and shell-only/1/5/10/20
benchmarks use a self-contained local HTTP fixture. Three runs loaded 20
tabs. Automated 404/500 navigation remained alive and reached page-load
Finished. Interactive KDE Wayland/X11 and most Compatibility Suite cases
remain unavailable/blocked. The Rust execution count is 44 tests, not
the historical assumed 42. v0.1.4 remote CI succeeded; v0.1.5 remote CI
depends on the milestone commit and fresh run. Existing limitations below
remain in force. v0.1.5 remote CI run 51366190687 passed.

## v0.1.3 verification update

Remote CI passed for two recorded commits, and AppImage smoke launch
passed on this host. Interactive KDE Wayland and native X11 QA remain
blocked/incomplete, the 23-test compatibility suite was not fully
executed, and the 20-tab benchmark is blocked by the validation hook
cap (1–10). Shell-only memory, fresh suspension/resume/close, CPU idle,
and full per-process 20-tab evidence remain incomplete. See
`docs/validation/RELEASE_CONFIDENCE_REPORT.md`.

## v0.1.4 verification update

The validation hook limit that prevented 20-tab execution was raised to
100 and an updated v0.1.1 AppImage loaded 20 tabs in three benchmark runs.
The 20-tab result is:
PSS 723.3/732.1/730.2 MB (median 730.2 MB), RSS 3518.4/3528.3/3520.5 MB
(median 3520.5 MB), 24 processes. This fixes 20-tab execution evidence,
not all remaining desktop/compatibility QA.

Honest inventory — each item states impact and where it is tracked.
(Milestone snapshot: `docs/validation/UPDATED_KNOWN_LIMITATIONS.md`.)

## Engine / platform (Tauri 2 + Wry + WebKitGTK 4.1, Linux)

1. **Multi-tab uses Tauri's `unstable` multiwebview.** Runtime-proven on
   KDE/Wayland (3-tab screenshot, 30 activation cycles, kill-9 restore),
   but the API is still unstable upstream; click-level drag-between-
   windows interaction is untested (single-window build). → R-12/D-07.
2. **GBM/EGL failure → blank window (mitigated, root cause external).**
   On the validation host, WebKitGTK's DMABUF renderer aborted (no Web
   processes ever started). v0.1.1 defaults
   `WEBKIT_DISABLE_DMABUF_RENDERER=1` (user env still wins). If media
   performance suffers on affected systems, unset it where GBM works.
3. **Plain `cargo build --release` is a dev-mode binary** (shell loads
   from Vite at localhost:5173; shows "Could not connect to localhost"
   without it). Standalone builds must use the Tauri CLI
   (`pnpm tauri build`), which enables `custom-protocol`. Documented in
   BUILD.md; verified AppImage standalone.
4. **Download pause/resume & progress not exposed** by Tauri/Wry events.
   Downloads complete with risk records; no fake pause control exists.
5. **Tracker blocking is navigation-level** (built-in domain list +
   HTTPS upgrade). Subresource filtering is infeasible through Tauri's
   public API (`on_web_resource_request` is tauri://-only, verified in
   pinned source); it requires a raw-Wry/WebKitGTK content-filter spike.
6. **DevTools inspector is debug-only** in this build configuration;
   release returns an explicit error. No per-request network inspector
   or certificate viewer data is exposed by the engine integration —
   the panel states this instead of fabricating entries. DNS A/AAAA
   (system resolver) and JSON pretty-print work.
7. **Permission flow is deny-first**: the synchronous engine handler
   cannot await UI input (GTK deadlock), so unknown requests are denied
   and surfaced; granting in Privacy Center + reload enables access.
8. **Memory shape**: each live tab costs ≈40 MB PSS (one WebProcess per
   tab; network process shared per context; shell has its own context
   pair). PSS totals: 1 tab ≈360 MB, 5 ≈533 MB, 10 ≈717 MB. Suspension
   reclaims ≈34 % at 5 tabs. The PRD RSS-based RAM KPI needs redefinition
   in PSS terms (D-03/D-04).
9. **Chrome extensions unsupported** (WebKitGTK); built-in modules only.

## Product completeness

10. **Linux only.** Windows/macOS adapters (WebView2/WKWebView) unbuilt
    and unvalidated; no cross-platform claims.
11. **Unsigned builds only.** No update channel exists yet; signed
    updates are deferred until trust model + key custody are designed
    (D-06). Flatpak is planned, not built (runtime-contents spike first).
12. **No sync** (FR-15 deferred, no protocol), no password-manager/
    autofill claims, no print/PDF UI, single-profile UI (storage layer
    supports profiles; switching UI absent), groups/workspaces are
    domain-only (no UI yet), backup export has no UI yet.
13. **A11y/i18n partial**: shortcuts/focus/reduced-motion exist; WCAG AA
    audit, AT-SPI validation, and string externalization pending.
14. **Desktop click-level QA pending**: multi-tab creation/switching,
    address typing, permission prompt click-through, and X11 backend
    were validated via equivalent internal paths + screenshots, not
    synthetic clicks (Wayland forbids them). Reproducible manual
    checklist: `docs/validation/DESKTOP_VALIDATION_REPORT.md`.
15. **Benchmark scope**: local test pages only; 5 s settle (not 60 s),
    20 s CPU sample (not 5 min), no S5 heavy-media run, no real-network
    cold start. Suite: `tests/benchmark/validation_bench.py`.
