# Desktop Validation Report — v0.1.1 (Priority A)

Date: 2026-12-23 · Host: KDE Plasma/Wayland (kwin_wayland, session
unlocked during this milestone; it was locked during v0.1.0 validation) ·
EndeavourOS, kernel 7.3.9-arch1-1 · WebKitGTK 2.54.5 · Tauri 2.13.1.

## Method

Real launches of the release binary (and the AppImage) on the live KDE
Wayland desktop, observed via Spectacle screenshots, process inspection,
application logs (stderr, host-only), SQLite state, and a local test HTTP
server. Wayland forbids synthetic input from other processes (no
xdotool/ydotool/wtype present; XTest does not reach Wayland-native
surfaces), so click/typing-level interaction was exercised through the
same application paths via the env-gated QA hook
(`MAGNOA_VALIDATION_*`, see DEVELOPMENT.md) and is listed as remaining
manual QA below — not silently claimed.

## Confirmed findings

### F-A1 (bug, fixed): blank window on Wayland without DMABUF workaround
First real-Wayland launch: window mapped, but no WebKitWebProcess ever
started and no navigation occurred ("Could not create GBM EGL display"
in log). `WEBKIT_DISABLE_DMABUF_RENDERER=1` made rendering work
immediately. Root cause is environment GBM/EGL creation failure
(hybrid-GPU/render-node class issue), but the failure mode (blank
window) is unacceptable. **Fix in v0.1.1:** `run()` sets the env var to
`1` unless the user already set it. Verified: plain launch now renders
(screenshot evidence below) with no manual env.

### F-A2 (build footgun, documented): plain `cargo build --release` is dev-mode
A cargo-built binary loads the shell from `http://localhost:5173`
("Could not connect to localhost" when Vite is down). Source-verified
cause (`tauri-build` 2.8.1 `is_dev()`): dev mode = tauri crate compiled
without the `custom-protocol` feature, which only the Tauri CLI enables.
The v0.1.0 binary that "worked standalone" was the CLI-built one.
**Fix:** BUILD.md now documents the canonical standalone build
(`pnpm tauri build --no-bundle` / AppImage); the AppImage was verified
standalone with Vite stopped (full shell screenshot).

## Scenario results (real desktop)

| Scenario | Result | Evidence |
|---|---|---|
| Window lifecycle (open/close) | Pass | Window appears titled "Magnoa" on KDE; closes with process |
| Rendering (shell + page) | Pass (after F-A1 fix) | Screenshots: shell chrome (tabs/toolbar/status bar) over rendered local page |
| Multi-tab (3 tabs) | Pass | Screenshot shows 3 tabs; non-active restored tabs labeled "(suspended)" |
| Rapid tab switching + reloads | Pass | 30 activation cycles + reloads via QA hook, process alive, 36 page-load events (`STABILITY_TEST_REPORT.md`) |
| Download (regular + dangerous type) | Pass | Files saved; DB rows completed/safe & dangerous (`PRIVATE_BROWSING_AUDIT.md`) |
| Permission prompt flow | Partial | Engine handler registered and deny-by-default verified in code+unit policy tests; live site prompt click-through pending manual QA (deny-first banner flow in UI) |
| Session restore | Pass | kill -9 → relaunch restored 3 tabs (screenshot) |
| Failed navigation (404) | Pass | Page-load Finished, app alive |
| Private tab | Pass | Runtime audit, see `PRIVATE_BROWSING_AUDIT.md` |
| X11 backend | **Not tested — blocked** | No X11 session available (Wayland host; Xwayland is rootless-translated only). Procedure below |

## Remaining manual QA (reproducible procedure, unlocked desktop)

1. Launch `./target/release/bundle/appimage/Magnoa_0.1.1_amd64.AppImage`.
2. Click **+** (new tab), type a URL in the address bar, Enter; verify load.
3. Ctrl+T / Ctrl+W / Ctrl+Tab; drag a tab between two windows if multi-window
   is exercised later (single-window build today).
4. Click the downloads/privacy/bookmarks/history/settings icons; toggle theme.
5. Visit a page requesting camera/mic (e.g. `https://webcamtests.com` or a
   local getUserMedia page): expect denial + banner; grant in Privacy
   Center, reload, expect prompt again only if unremembered.
6. Download a file from a link click; verify panel entry + risk badge.
7. Close window normally; relaunch; verify tab restore. Repeat with
   `kill -9` on the process for abnormal termination.
8. X11: log into a Plasma X11 session (or `GDK_BACKEND=x11` under a real
   X server — Xwayland rootless in this environment cannot validate X11
   rendering/input faithfully) and repeat steps 1–7.

## Verdict

Real-desktop rendering, window lifecycle, multi-tab model, suspension
labels, restore and AppImage standalone operation are proven on KDE
Wayland. Two real defects were found and addressed (F-A1 code fix,
F-A2 documentation/build clarification). Click-level interaction QA is
explicitly pending per the checklist above — not claimed as done.
