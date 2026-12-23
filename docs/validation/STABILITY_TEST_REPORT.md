# Stability Test Report — v0.1.1 (Priority D)

All scenarios were executed against the release binary (Wayland desktop
unless noted). "Activations" were driven through the same internal code
paths the IPC commands call (Wayland forbids synthetic external input);
click-level equivalents remain in the desktop manual checklist.

| Scenario | Procedure | Result |
|---|---|---|
| Repeated navigation | 30-cycle hook: round-robin activation + `location.reload()` on even cycles, 3 tabs | Completed; 36 page-load events; process alive at end |
| Rapid tab switching | Same 30-cycle run (activate every tab in rotation, 200 ms pacing) | No crash/deadlock; duplicate-create guard (F7) in place for races |
| Open/close tabs | QA hook created 1/3/5/10 tabs per run across benchmark suite; close paths unit-tested (manager) + runtime closes during kill/restore runs | No leaked processes after exit in any run |
| Window close / shutdown | Window close via process termination in tests; snapshot persisted on every mutation | Relaunch restores correctly (below) |
| Session restoration after **kill -9** | 3 tabs open → SIGKILL → relaunch | Screenshot: all 3 tabs restored (active + 2 suspended), log `session snapshot restored tabs=3` |
| Failed navigation (HTTP 404) | Homepage → local 404 URL | Load finishes (engine error page), app alive, history recorded |
| Invalid URL handling | Scheme guard (F4): `javascript:`/`data:`/custom templates rejected at `nav_go`; unit tests | Guarded (unit-proven; no runtime click test) |
| Download errors | Attachment 200 + dangerous-type downloads to test dir | Completed rows recorded; dangerous classified (exe). Mid-transfer failure injection (server drops connection) **not tested** — tracked below |
| Abnormal termination | kill -9 (above) | Restore works; DB integrity untouched |

## Bugs found & fixed during this milestone

- **F6** NavHistory: engine Back truncated forward history — fixed with
  neighbour-match index moves + regression test
  (`nav_history_back_forward_via_commit_preserves_forward_stack`).
- **F7** Duplicate webview creation race on rapid activate — registry
  guard in `create_tab_webview`.
- **F8** Random-tab activation fallback on parse failure in close path —
  explicit parse handling.
- **F1** (also stability-critical on affected systems) blank window via
  GBM/EGL failure — DMABUF-disable default (desktop report).

## Not yet covered (explicit)

- Click/typing-level interaction (needs unlocked-session manual QA or a
  future WebDriver harness — desktop report checklist).
- Server-abort mid-download, corrupt-DB fault injection
  (`open_or_rebuild` path is code-reviewed + unit-adjacent, not
  fault-injected), window-drag between windows (single-window build),
  sleep/resume of the OS, GPU-process crash injection.
- Long-duration soak (hours) — longest continuous run this milestone
  was the ~2 min suspension/resume benchmark; no leak trend observed
  in PSS series (flat 352–354 MB across 60 s of polls).

## Verification commands (all green at milestone end)

`cargo fmt --all --check` · `cargo test --workspace` (44 passed) ·
`cargo clippy --workspace --all-targets` (0 warnings) ·
`pnpm typecheck` · release + AppImage builds.
