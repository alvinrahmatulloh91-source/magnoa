# Interactive Desktop QA Results — v0.1.3

## Environment

- 2026-12-23
- OS: EndeavourOS
- Kernel: 7.3.9-arch1-1
- Session environment: `XDG_SESSION_TYPE=wayland`,
  `WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:0`
- loginctl sessions showed tty/seat entries but did not establish a
  genuine interactive KDE Plasma Wayland desktop session usable for
  click automation.
- WebKitGTK: 2.54.5

`DISPLAY=:0` and Wayland environment variables are not evidence of a
native KDE X11 session. A genuine X11 session was not identified.

## Executed smoke

| Scenario | Status | Actual |
|---|---|---|
| Launch AppImage | PASS smoke | Started, restored 1 tab, created content webview, HTTPS DuckDuckGo navigation/load Finished |
| Real KDE Wayland interaction | BLOCKED | No reliable synthetic or human-controlled desktop session capture/automation in this tool context |
| Native KDE X11 | BLOCKED | No genuine X11 session available |

## Required manual checklist

| Scenario | Status | Blocker/reproducible procedure |
|---|---|---|
| Multiple tabs | BLOCKED | Run in unlocked KDE session; open 3 tabs and record screenshot/log |
| Tab switching | BLOCKED | Click/switch and use Ctrl+Tab; record active tab/page |
| Close/reopen tabs | BLOCKED | Close/reopen and verify state/history |
| Navigation/HTTPS | Smoke PASS / interactive BLOCKED | Type HTTP/HTTPS URLs; verify redirects/certificate/error handling |
| Downloads | BLOCKED | Download benign file and dangerous fixture; verify save/risk UI |
| Permission prompts | BLOCKED | Request camera/location/mic using controlled local fixture |
| Private tabs | BLOCKED | Normal/private storage/history/cookie comparison and disk audit |
| Session restoration | Prior evidence; fresh interactive BLOCKED | Normal close and forced termination relaunch |
| Suspension/resume | Partial benchmark; interactive BLOCKED | Observe inactive-tab suspension and activation |
| Normal shutdown | BLOCKED | Close window; verify clean process exit/profile data |
| Abnormal recovery | Prior evidence; fresh interactive BLOCKED | Terminate process and relaunch |

## Evidence limitation

An AppImage log/page-load smoke is not equivalent to interactive desktop
QA. No screenshots or pass/fail claims are fabricated for blocked scenarios.
