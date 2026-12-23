# Magnoa v0.1.6 — Known-Target Desktop Automation Smoke

Date: 2026-12-23

## Result

**BLOCKED — controlled KDE Wayland automation was not established.**

No sentinel was sent to Magnoa in this phase. KWin/Wayland window
identification and reliable address-bar focus could not be verified, so
the stop condition applied. This is not a browser defect finding and must
not be converted to desktop-QA PASS.

## Environment

- EndeavourOS
- KDE Plasma 6.8.4 / Plasma Wayland
- loginctl: active KDE session, `Type=wayland`
- `WAYLAND_DISPLAY=wayland-1`
- `XDG_SESSION_TYPE=wayland`
- `DISPLAY=:0` (Xwayland :0, not native KDE X11)
- ydotool 1.0.4-3
- wtype 0.4-2
- Magnoa implementation baseline v0.1.1
- AppImage/standalone process used for target investigation

## ydotool audit

Initial audit:

- user ydotool service was inactive/dead.
- no ydotool daemon process was running.
- no persistent ydotool socket was found.

After `systemctl --user start ydotool`:

- daemon `/usr/bin/ydotoold` was running as the `aven` user;
- `/run/user/1000/.ydotool_socket` existed as `srw------- aven aven`;
- `ydotool type` completed with exit status 0 in the session.
- `/dev/uinput` is `root:input`, mode 660.
- `aven` is not a member of the `input` group in the inspected account
  (`id`/`getent group input` showed no input membership).
- the uinput ACL may permit access in this session; no privileged
  daemon or uinput configuration was changed for this smoke.

An exit status of 0 was not treated as evidence of successful desktop
input. ydotool was not sent scoped sentinels until target and focus could
be verified.

## Window identification

Attempts to identify Magnoa deterministically:

- process list identified a `magnoa` process;
- title text `Magnoa` was visible in compositor/title context;
- `wmctrl -lx`/`wmctrl -lG` did not enumerate Wayland windows;
- X11 tools against `DISPLAY=:0` only reached Xwayland and did not provide
  a deterministic Magnoa Wayland window identity;
- KWin D-Bus active-output worked, but active-window/query calls did not
  provide usable scoped Magnoa window data/reply;
- KWin scripting was evaluated as a window-activation mechanism, but a
  loaded/started scoped script did not reliably activate/identify
  Magnoa in the screenshot.

Therefore Magnoa could not be identified deterministically enough to
qualify as a target for synthetic input.

## Address-bar focus method

Candidate method:

1. activate exact Magnoa window;
2. use compositor/window focus confirmation;
3. use `Ctrl+L` or click known address-bar coordinates;
4. type a sentinel;
5. verify sentinel using a non-screen-only mechanism and/or controlled
   screenshot/OCR;
6. clear and navigate to local fixture.

No candidate produced reliable target/focus verification. No address-bar
coordinate or focus state was asserted as valid.

## Procedure

Before each attempt:

- record session/display/environment;
- record ydotool daemon/socket/process;
- identify Magnoa process/title;
- capture before screenshot;
- ensure no real credentials or personal data are in target.

Stop condition: stop if target/focus/sentinel cannot be verified.

## Individual attempts

### Attempt 1 — heuristic Alt-Tab activation

- Used Alt+Tab-style ydotool key sequence.
- Captured after screenshot.
- Result: VS Code/desktop/other visible windows remained uncertain;
  Magnoa title context was not deterministically confirmed as active.
- Sentinel: **not sent**.
- Local navigation: **not sent**.
- Classification: BLOCKED.

### Attempt 2 — scoped KWin scripting activation

- Loaded a temporary KWin declarative script intended to find a caption
  containing `Magnoa` and activate it.
- Started the scripting service and captured desktop.
- Result: target still could not be reliably identified/activated.
- The active KWin query did not provide a usable Magnoa window reply.
- Sentinel: **not sent**.
- Local navigation: **not sent**.
- Classification: BLOCKED.

No privileged input configuration or uinput group change was made for
this smoke.

## Evidence

Relevant evidence captured during readiness/investigation:

- ydotool process, socket and service status;
- Magnoa process;
- fullscreen screenshots showing desktop/window uncertainty;
- KWin D-Bus query responses;
- `/run/user/1000/.ydotool_socket` ownership/mode;
- launch log showing Magnoa process/content webview/page-load events.

Screenshots were not used as the sole evidence. They also did not prove
address-bar focus.

The task requires sentinel appearance in the target. It was intentionally
not typed because target/focus verification failed.

## Limitation

- ydotool virtual-input status may depend on compositor and seat policy;
- no known Wayland-native window-list/focus API is established;
- `wmctrl` does not enumerate Wayland windows;
- Xwayland is not native KDE X11;
- KWin scripting activation did not produce reliable evidence;
- no safe non-screen-only DOM/address-bar verification channel is known
  for this app in the current environment;
- Magnoa process log cannot prove keyboard focus or typed text.

## Local fixture navigation

Not attempted because address-bar focus/target activation failed.
Controlled local HTTP fixture navigation remains pending.

## KDE Wayland QA decision

**KDE Wayland is not yet proven suitable for controlled desktop QA.**

It should remain under investigation for controlled smoke. If
owner-approved Wayland-native window identification/focus APIs, KWin
automation, or a stable assistive input mechanism are available, repeat
this smoke. Until then, a dedicated VM or other approved desktop QA
infrastructure should be evaluated rather than claiming Wayland automation
works.

Native X11 remains a separate blocker and Xwayland must not substitute.
