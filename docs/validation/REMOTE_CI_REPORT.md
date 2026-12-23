# Remote CI Verification Report — v0.1.2

**Status:** Remote CI evidence obtained after repository creation.

## GitHub Actions run

- Repository: https://github.com/alvinrahmatulloh91-source/magnoa
- Run: https://github.com/alvinrahmatulloh91-source/magnoa/actions/runs/51332838413
- Commit/branch: `5adf335ecd4b9151f41bced78a7e25f35f27cd91` / `main`
- Run result: success
- Started/completed: 2026-12-23T12:31:23Z / 2026-12-23T12:50:32Z

| Remote job | Result |
|---|---|
| Rust (fmt, clippy, test) | Pass |
| Dependency audit | Pass |
| Frontend (typecheck + production build) | Pass |
| Release build | Pass |
| AppImage build (smoke) | Pass |

The repository and remote evidence did not exist in the original supplied
checkout; this run was created and pushed after initializing Git locally
and authorizing GitHub.

## Local CI-equivalent evidence (2026-12-23)

| Check | Result | Evidence |
|---|---|---|
| Rust format | Pass | `cargo fmt --all --check` exit 0 |
| Clippy | Pass | `cargo clippy --workspace --all-targets -- -D warnings` exit 0 |
| Workspace tests | Pass | 44 unit tests; 0 failures |
| Cargo audit | Pass locally | `cargo audit`: 404 locked dependencies scanned, 1689 advisories loaded, no vulnerabilities reported |
| Frontend typecheck | Pass | `pnpm --dir apps/desktop typecheck` exit 0 |
| Frontend production build | Pass | Vite 1688 modules, exit 0 |
| Release build | Pass | `cargo build --release --workspace --locked` exit 0 |
| AppImage | Pass | Tauri AppImage bundle completed; 105.69 MiB |

The AppImage was built with the installed Tauri CLI through
`pnpm --dir apps/desktop exec tauri build --bundles appimage`.
The workflow previously used `pnpm --dir apps/desktop tauri build`,
which failed locally (`ERR_PNTRY...`/`Command "apps/desktop" not found`
with the installed pnpm); the workflow is corrected to `exec tauri`.

## Remote run status

The first remote run completed successfully across all configured jobs.
This is evidence for the recorded commit and runner configuration; repeat
it for later commits and do not infer future stability from one run.

## Reproducible procedure

On an authorized checkout:

1. Restore repository metadata and configure an authorized remote.
2. Push the intended branch/PR (do not claim write access merely from a
   fork/checkout).
3. Open Actions → CI and record run URL, commit SHA, and runner.
4. Download logs for rust, audit, frontend, release-build, and appimage.
5. For audit findings: identify advisory/package/version, affected
   target/platform, call path, and whether Magnoa enables the affected
   code; do not upgrade solely because an advisory exists.
6. If any job fails, attach the complete failing step and investigate
   from source; rerun only after a documented fix or a justified
   workflow correction.

## Audit remediation policy

- Vulnerability is applicable and reachable: patch/upgrade or mitigate;
  document and test.
- Vulnerability is platform/tool-only or affected code is unreachable:
  record rationale and owner rather than blind upgrades.
- Transitive dependency: assess direct dependency constraints and
  alternatives; prefer a minimal tested upgrade.
- No lockfile or remote evidence: not approved for release claims.
