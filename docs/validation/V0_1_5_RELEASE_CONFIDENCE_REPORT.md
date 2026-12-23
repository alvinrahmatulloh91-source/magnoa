# Magnoa v0.1.5 — Release Confidence Report

Date: 2026-12-23
Implementation baseline: v0.1.1
Architecture: Tauri 2 + Wry + WebKitGTK 4.1

## Executed

- Repository/remote CI: v0.1.4 run 51347625201 and v0.1.5 run
  51366190687 succeeded.
- Rust 44 tests passed (17 + 5 + 8 + 7 + 7 unit tests; 44 total).
- Cargo fmt, clippy `-D warnings`, cargo audit, frontend typecheck/build,
  release build, and AppImage build passed locally.
- Reproducible local benchmark server eliminated the dev-server
  dependency; shell-only, 1, 5, 10, and 20-tab scenarios ran three times.
- 20 tabs loaded in all runs.
- COMP-BEH-03 404/500 automated navigation was attempted; both returned
  Started/Finished and the application remained alive.

## Benchmark

| Scenario | PSS median | RSS median | Processes |
|---|---:|---:|---:|
| Shell-only | 228.5 MB | 469.9 MB | 3 |
| 1 tab | 306.2 MB | 758.6 MB | 5 |
| 5 tabs | 401.7 MB | 1340.7 MB | 9 |
| 10 tabs | 534.6 MB | 2095.3 MB | 14 |
| 20 tabs | 749.7 MB | 3525.3 MB | 24 |

Fixture: trivial local HTTP page. Results are not representative of
real-world pages/media.

## Closure assessment

v0.1.5 is **not ready for closure** under the proposed end-to-end gate:
interactive desktop QA and most compatibility cases remain unavailable.
Automated runtime/benchmark work is complete enough to report; desktop
compatibility and lifecycle claims require a controlled KDE session.
