# Magnoa v0.1.4 — Compatibility Completion & Interactive QA Plan

## Scope

Complete the existing 23-test Compatibility Suite and controlled
interactive KDE QA; do not add or replace tests with a smaller sample.

## Blockers observed

- No reliable human-controlled or synthetic-click KDE desktop session:
  only Wayland environment variables and an X11 variable are available.
- No native KDE X11 session was identified.
- No desktop automation tool (ydotool/wtype/xdotool) is available.
- The app's 23-case suite requires UI interaction and controlled
  fixtures that cannot be inferred from process logs.

## Execution rule

NOT RUN or BLOCKED must remain BLOCKED/NOT RUN. A page-load log or
validation-hook tab creation is not a substitute for the related UI,
DOM, storage, download, permission, private, or session procedure.
