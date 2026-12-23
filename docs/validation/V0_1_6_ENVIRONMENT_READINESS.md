# Magnoa v0.1.6 — Environment Readiness

Date: 2026-12-23

## Repository

- Valid Git checkout; `main` tracking `origin/main`.
- Remote CI: v0.1.5 and prior milestones have recorded successful runs.
- This report is infrastructure evidence only and does not modify the
  browser implementation or architecture.

## Readiness commit CI

- Commit: `e167a60`
- Run: https://github.com/alvinrahmatulloh91-source/magnoa/actions/runs/51378008551
- Status: success
- Rust, dependency audit, frontend, release build, and AppImage jobs:
  success.

## Current KDE session

`loginctl` reports an active session:

- Desktop: KDE
- Type: wayland
- State: active

Processes include `kwin_wayland`, `plasmashell`, and `Xwayland`.
`WAYLAND_DISPLAY=wayland-1`, `XDG_SESSION_TYPE=wayland`, and
`DISPLAY=:0` are present. `Xwayland :0` is present but is not native KDE
X11; it must not be reported as native X11 evidence.

## Wayland automation readiness

`ydotool 1.0.4-3` was installed and a user `ydotool.service` is active.
The daemon start and ydotool command invocations completed successfully,
but this alone does not prove correct desktop control. An attempted
controlled navigation needed explicit focus/coordinates and was not
accepted as desktop QA evidence.

Readiness verdict:

- **Infrastructure: READY FOR LIMITED CONTROLLED TESTING**, subject to
  verified ydotool focus/coordinate/mouse/keyboard behavior.
- **Desktop QA complete: NOT READY / NOT CLAIMED**.
- Synthetic input remains dependent on compositor/seat/session permissions
  and must be validated against a known focused target.

## Native X11 readiness

The active login session is Wayland. `plasma-x11-session`/the native X11
session package is not installed or available under that package name,
and no genuine native KDE X11 login session was identified.

Verdict: **BLOCKED**; Xwayland is not substitute evidence.

## VM feasibility

- `/dev/kvm` exists and Intel virtualization is enabled.
- Docker 29.10.2 is available.
- QEMU desktop/base executables are not currently installed.
- `qemu-system-x86_64` and `virt-manager` are unavailable.
- Docker is not sufficient evidence for a dedicated desktop VM: GUI,
  GPU/Wayland compositor, input and RDP/remote-desktop setup must be
  provisioned and validated.

Verdict: **VM EVALUATION FEASIBLE; VM NOT READY**. QEMU or approved VM
infrastructure must be provisioned before a dedicated VM is used.

## Existing Wayland vs VM decision

The existing active KDE Wayland session has stronger bare-metal/fidelity
value and should be prioritized for controlled QA if ydotool focus and
input can be verified reproducibly. A dedicated VM should be evaluated
next only if the existing session cannot provide controlled, reproducible
input or if isolation/repeatability requires it.

## Security/reproducibility considerations

- Use an isolated QA user/profile and download directory.
- Do not enter real credentials or use personal/private browsing data.
- Redact screenshots/logs and retain a list of captured secrets/URLs.
- Freeze OS/kernel, KDE, GPU/driver, WebKitGTK, Tauri/Wry and AppImage
  build for a run set.
- Record whether ydotool uses virtual input and document seat/uinput
  permissions.
- VM evidence must be labeled VM and not extrapolated to bare metal.

## Recommended next gate

Execute a known-target smoke in the active KDE Wayland session:

1. open Magnoa and place/activate a known window;
2. use ydotool to focus a known address bar or text field;
3. type a unique sentinel and verify it appears;
4. clear the field and type an isolated local URL;
5. capture before/after screenshots and application logs;
6. repeat twice.

If focus/typing cannot be verified reproducibly, mark controlled Wayland
QA blocked and evaluate provisioned dedicated VM infrastructure. Native
X11 remains blocked unless a genuine Plasma X11 session is available.
