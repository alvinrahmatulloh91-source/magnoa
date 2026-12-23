# Desktop QA Report — v0.1.2

## Environment

- 2026-12-23
- Session type: Wayland (`XDG_SESSION_TYPE=wayland`,
  `WAYLAND_DISPLAY=wayland-1`)
- X11 display: `DISPLAY=:0` is present (XWayland-style environment), but
  no native KDE X11 session was identified.
- Release binary and 105.69 MiB AppImage built locally.
- Smoke launch: binary ran with
  `WEBKIT_DISABLE_DMABUF_RENDERER=1`; logs showed shell and content
  webview creation, HTTPS navigation to DuckDuckGo, and Started/Finished
  page-load events.

## Current evidence

| Scenario | Status | Evidence / limitation |
|---|---|---|
| Launch application | Pass (smoke) | Release binary started; shell/content webview created |
| Open multiple tabs | Partial | Existing v0.1.1 evidence: 3-tab desktop screenshot; not re-executed by click automation here |
| Switch tabs | Partial | Existing 30-cycle QA-hook evidence; manual click-through pending |
| Close/reopen tabs | Pending | No authoritative interactive session evidence in this run |
| Navigate pages | Pass (smoke) | DuckDuckGo HTTPS navigation and load finish |
| Download files | Pending | Existing reported live/unit evidence; no link click performed |
| Permission prompts | Pending | Cannot claim interactive prompt handling |
| Restore sessions | Pending | Existing kill-9 restore evidence in prior report; re-run pending |
| Suspend/resume | Partial | Existing benchmark evidence; interactive resume pending |
| Private tabs open/close | Pending | Prior audit evidence only |
| Normal exit | Pending | Smoke process was terminated by timeout, not normal exit |
| Abnormal termination recovery | Pending | Prior kill-9 evidence only |
| KDE X11 | Blocked | Native X11 session unavailable |

## Required interactive procedure

Run from an unlocked KDE Wayland session and record result/log/screenshot:

1. Launch binary/AppImage; verify no crash and shell/page render.
2. Open 3 tabs, navigate distinct sites, switch and close tabs.
3. Close/reopen tabs and close/reopen with normal window exit.
4. Download a benign text file and a risky executable/archive sample;
   verify destination/risk indication.
5. Visit a local page requesting permission and verify deny/prompt/
   remember behavior; do not use real secrets or media unnecessarily.
6. Restore sessions after normal exit and after forced process
   termination.
7. Allow an inactive tab to suspend, resume it, and compare state.
8. Open private tab, test isolation, close, and inspect no private
   snapshot/history entry.
9. Repeat launch and core tab/navigation scenarios in a native KDE X11
   session if available.

For each run record: host/OS/kernel/desktop/WebKit/Tauri versions,
steps, expected, actual, pass/fail, screenshot/log names, and known
limitations. Automated rendering or engine hooks are not substitutes
for this checklist.
