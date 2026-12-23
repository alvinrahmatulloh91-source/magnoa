# Magnoa v0.1.5 — Requirements Matrix

| Area | Status | Evidence |
|---|---|---|
| Remote CI | v0.1.4 and v0.1.5 pass | GitHub runs 51347625201 and 51366190687 |
| Rust quality | Pass local | 44 tests, fmt, clippy |
| AppImage | Pass smoke/build | Standalone build and local launch |
| 20-tab benchmark | Pass execution | 20 tabs loaded three runs |
| Memory benchmark | Partial | 3-run shell/1/5/10/20; trivial fixture |
| Compatibility | Mostly incomplete | 23 IDs preserved; 1 smoke HTTPS, 1 smoke 404/500 |
| Interactive desktop | Blocked | Controlled KDE session unavailable |
| Signed updates | Deferred/design only | No updater implementation |
| CEF | Deferred | Architecture unchanged |
