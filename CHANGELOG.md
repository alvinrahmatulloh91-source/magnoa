# Changelog

## 0.1.1 — 2026-12-23 (validation & hardening)

### Fixed (from real-desktop + security audits)
- Blank window on GBM-failing systems: default `WEBKIT_DISABLE_DMABUF_RENDERER=1`
  (user env still wins); verified rendering on KDE/Wayland.
- Full URLs no longer written to logs (host-only, PRD 10.8).
- Downloads from private tabs are no longer persisted to the downloads DB.
- Navigation/bookmark scheme guard (http/https/about only).
- Permission responses reject empty origins.
- Back/Forward history commits no longer truncate the forward stack.
- Duplicate webview creation race guard; safer tab-close activation.
- BUILD.md corrected: plain `cargo build --release` is a dev-mode binary
  (needs Vite); standalone builds use the Tauri CLI (custom-protocol).

### Added
- CI workflow (fmt/clippy/tests/audit/frontend/AppImage) in
  `.github/workflows/ci.yml` (first remote run still pending).
- Reproducible benchmark suite `tests/benchmark/validation_bench.py` and
  QA env hook (`MAGNOA_VALIDATION_*`, off by default).
- Validation reports in `docs/validation/` (desktop, security hardening,
  private-browsing audit, performance, stability, CI/distribution,
  updated matrix + limitations).
- AppImage verified bit-reproducible with fixed `SOURCE_DATE_EPOCH`.

### Measured
- Startup→page-finished median 0.386 s (Wayland, local page, n=5).
- PSS: 1 tab ≈360 MB, 5 ≈533 MB, 10 ≈717 MB; suspension reclaims ≈34 % at
  5 tabs; idle CPU ≈0.05 % of one core (20 s sample).

## 0.1.0 — 2026-12-23 (first working build)

### Added
- Rust workspace: domain crates `browser-core`, `privacy-engine`,
  `security-engine`, `storage-engine`, `developer-tools` (42 unit tests).
- Tauri 2 host with Wry/WebKitGTK multi-webview tabs (unstable feature),
  navigation/page-load/title/download/permission/new-window handlers.
- React/TypeScript shell: tab bar, address/search bar, back/forward/
  reload/stop/home, bookmarks (star + panel), history (search/clear),
  downloads panel with risk assessment, Privacy Center (stats, per-site
  levels, permission grants/revoke), settings (theme, search engine,
  homepage, tab suspension timeout), developer panel (inspector in debug,
  DNS lookup, JSON viewer).
- Per-profile SQLite storage with migrations; session snapshot/restore
  (private tabs excluded/persisted nowhere); tab suspension by webview
  destruction.
- AppImage packaging (verified running); MPL-2.0 LICENSE; CycloneDX SBOM
  and third-party notices under `docs/release/`.
- Docs: BUILD/DEVELOPMENT/ARCHITECTURE/SECURITY/KNOWN_LIMITATIONS,
  engine validation report with measured startup/RSS/PSS baseline.

### Known issues
See `KNOWN_LIMITATIONS.md` (download pause unsupported by engine,
navigation-level tracker blocking, release devtools gated, deny-first
permission flow, Linux-only, unsigned builds).
