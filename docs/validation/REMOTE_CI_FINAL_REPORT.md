# Remote CI Final Report — v0.1.3

## Repository

- Valid Git checkout: yes.
- Remote: `origin https://github.com/alvinrahmatulloh91-source/magnoa.git`.
- Branch: `main`.
- Working tree: clean at the time of verification.
- Local `main` and `origin/main`: aligned at prior report commit
  `4474dff3bd1cec3a306e33c7df2b461f7d563ad3` before this report commit.

## CI workflow

The workflow contains Rust, dependency audit, frontend, release-build,
and AppImage jobs. YAML parses locally and is on `main`.

## Verified remote runs

| Run | Commit | Result | URL |
|---|---|---|---|
| 51332838413 | 5adf335ecd4b9151f41bced78a7e25f35f27cd91 | Success | https://github.com/alvinrahmatulloh91-source/magnoa/actions/runs/51332838413 |
| 51336867246 | 4474dff3bd1cec3a306e33c7df2b461f7d563ad3 | Success | https://github.com/alvinrahmatulloh91-source/magnoa/actions/runs/51336867246 |
| 51340453330 | 4e87eabc22d4898cd4a134dc766086fc1fb549fd | Success | https://github.com/alvinrahmatulloh91-source/magnoa/actions/runs/51340453330 |

All five configured jobs passed in runs 51336867246 and 51340453330:

- Rust (fmt, clippy, test)
- Dependency audit
- Frontend (typecheck + production build)
- Release build
- AppImage build (smoke)

## Scope

This proves those two recorded commits and runners passed under the
workflow configuration. It does not prove later changes, desktop
interaction, or cross-distribution behavior.
