# Updated Roadmap — post v0.1.2

## Current gate

v0.1.2 is a confidence/decision milestone. No next phase or engine
migration begins automatically.

## Completed

- Local CI-equivalent Rust/frontend/release/AppImage checks.
- Desktop Wayland smoke launch and evidence capture.
- Compatibility suite v0 structure.
- Tauri/WebKit vs CEF architecture comparison.
- PSS memory analysis.
- Signed update trust model.

## Immediate owner actions

1. Provide an authorized repository/remote/branch so remote CI can be run.
2. Ratify native Wayland/X11 QA ownership and execution environment.
3. Ratify Compatibility Suite v0 site/test set and CEF material-failure gate.
4. Decide whether a narrow raw-WebKit capability spike is required.
5. Approve D-06 trust-model components before updater implementation.
6. Approve or revise RAM methodology/threshold.

## Next implementation phase (owner approval required)

Do not silently proceed. Once owner approval is recorded:

- close desktop QA scenarios;
- run compatibility suite and retain public-site snapshots;
- address CI/remote failures;
- optionally execute narrow raw-engine POC if a stated capability remains blocking;
- only then revisit CEF POC/migration if compatibility gate and owner approval justify it;
- implement signed updates only after D-06 approval.
