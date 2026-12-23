# Magnoa v0.1.4 Release Confidence Report

Date: 2026-12-23
Baseline: Magnoa v0.1.1 implementation

## Progress

- Validation hook cap changed from 10 to 100.
- Updated AppImage built and smoke-tested.
- 20 tabs loaded in 3/3 runs.
- Consistent 1/5/10/20 memory benchmark executed 3 times.

## 20-tab evidence

Run 1: RSS 3518.4 MB, PSS 723.3 MB, 24 processes.

Run 2: RSS 3528.3 MB, PSS 732.1 MB, 24 processes.

Run 3: RSS 3520.5 MB, PSS 730.2 MB, 24 processes.

Medians: RSS 3520.5 MB, PSS 730.2 MB.

This resolves the previous “20 requested = 10 loaded” ambiguity.

## Remaining release blockers

- Interactive KDE Wayland QA unavailable.
- Native KDE X11 unavailable.
- Existing 23 compatibility tests largely not executed.
- Suspension/resume/close, shell-only, CPU idle, and per-process/soak
  measurements incomplete.
- CEF migration and signed updater remain deferred.

Release-confidence end-to-end is not established.
