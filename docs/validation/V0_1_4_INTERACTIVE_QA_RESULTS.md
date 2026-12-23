# Magnoa v0.1.4 Interactive QA Results

## Environment check

`XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1`,
`DISPLAY=:0`. These variables do not prove a genuine controlled KDE
Wayland or KDE X11 session.

No native KDE X11 session was identified. Available desktop tools
included Spectacle but no ydotool/wtype/xdotool.

## Status

| Scenario | Status |
|---|---|
| Launch smoke | PASS |
| Multiple tabs/switch/close/reopen | BLOCKED interactive |
| Navigation/HTTPS | BLOCKED interactive |
| Downloads | BLOCKED interactive |
| Permission prompts | BLOCKED interactive |
| Private tabs | BLOCKED interactive |
| Session restore | BLOCKED fresh interactive |
| Suspension/resume | BLOCKED interactive |
| Normal shutdown | BLOCKED interactive |
| Abnormal recovery | BLOCKED fresh interactive |
| Native KDE X11 | BLOCKED |

AppImage process/page-load smoke remains evidence only, not interactive QA.
