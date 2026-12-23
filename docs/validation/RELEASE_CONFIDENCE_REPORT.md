# Magnoa v0.1.3 Release Confidence Report

Date: 2026-12-23
Baseline: Magnoa v0.1.1
Architecture: Tauri 2 + Wry + WebKitGTK 4.1

## Executive status

The milestone does **not** establish release readiness. Repository,
remote CI, and basic AppImage execution evidence is stronger than before;
interactive desktop QA and almost all compatibility execution remain
blocked or not run. This report distinguishes evidence from assumptions.

## Evidence summary

| Area | Status | Evidence |
|---|---|---|
| Repository | Pass for validity/sync | Valid Git checkout, origin configured, clean `main`, remote and local HEAD aligned |
| Remote CI | Pass at sampled commits | GitHub Actions runs 51332838413 and 51336867246, all configured jobs success |
| AppImage launch | Pass smoke | v0.1.1 AppImage starts; session restore, content webview, HTTPS navigation and page-load events observed |
| Interactive desktop QA | Blocked | No reliable interactive desktop control/click automation in this environment; native KDE session/X11 evidence insufficient |
| Compatibility suite | 23 defined; not executed as a full suite | No broad engine/UI evidence sufficient to mark 23 cases |
| Performance | Partial | Reproducible 1/5/10/20 attempted; hook clamps to 10 and shell-only 20-tab evidence unavailable |
| Release audit | Partial | AppImage integrity/dependencies/licenses/SBOM reviewed; full runtime/security audit remains |

## Critical remaining risks

1. Interactive KDE Wayland and native X11 behavior is not fully evidenced.
2. 23 compatibility tests were not executed end-to-end.
3. 20 tabs cannot be exercised by the existing validation hook, which
   clamps `MAGNOA_VALIDATION_TABS` to 10.
4. Pause/resume downloads and subresource blocking remain limitations.
5. Private and permission behavior require fresh interactive/forensic runs.
6. AppImage and runtime dependency portability across systems is not
   established beyond this host.
7. No signed updater is implemented; unsigned release trust remains unresolved.

## Release recommendation

Do not claim broader beta readiness yet. A targeted beta can proceed only
after owners approve the risk acceptance and interactive/compatibility
blockers are executed or explicitly accepted with reproducible procedures.
