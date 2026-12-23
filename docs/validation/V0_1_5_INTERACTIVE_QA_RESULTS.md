# Magnoa v0.1.5 — Interactive QA Results

## Environment

`XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1`,
`DISPLAY=:0`. Environment variables alone do not establish a controlled
KDE Wayland or native KDE X11 session.

No genuine native KDE X11 session or desktop synthetic-input tool
(ydotool/wtype/xdotool) was available.

## Status

| Scenario | Status |
|---|---|
| Launch | PASS smoke |
| Multiple tabs/switch/close/reopen | BLOCKED |
| Navigation/HTTPS | Automated/partial; interactive BLOCKED |
| Downloads | BLOCKED |
| Permission prompts | BLOCKED |
| Private tabs | BLOCKED |
| Session restore | BLOCKED fresh |
| Suspension/resume | BLOCKED |
| Normal shutdown | BLOCKED |
| Abnormal recovery | BLOCKED |
| Native KDE X11 | BLOCKED |

AppImage/process/page-load logs are not interactive desktop QA.
