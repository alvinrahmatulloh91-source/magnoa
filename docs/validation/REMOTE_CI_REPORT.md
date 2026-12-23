# Remote CI Verification Report — v0.1.2

**Status:** BLOCKED for remote evidence. This supplied checkout has no
`.git` directory, no remote, and no GitHub/GitLab CLI. It cannot be pushed
or associated with a remote run.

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

No remote run URL, run ID, branch SHA, or remote job logs are available.
Accordingly, no remote CI success is claimed.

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
