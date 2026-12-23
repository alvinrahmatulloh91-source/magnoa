# Development Guide

## Layout

| Path | What lives there |
|---|---|
| `crates/browser-core` | Tab/window/workspace/session domain, navigation history, input resolution |
| `crates/privacy-engine` | Tracker filter, HTTPS-first, cookie levels, block statistics |
| `crates/security-engine` | Permission policy (default-deny), download risk, malicious-host filter |
| `crates/storage-engine` | Per-profile SQLite (rusqlite/bundled), migrations, backup export |
| `crates/developer-tools` | Header masking, JSON pretty-print, certificate model, system-resolver DNS |
| `apps/desktop/src-tauri` | Tauri host: composition, EngineAdapter wiring, IPC commands (`commands.rs` allowlist), webview lifecycle (`webview.rs`) |
| `apps/desktop/src` | React shell (features: tabs/browser/bookmarks/history/downloads/privacy/developer/settings) |
| `docs/planning` | Approved planning baseline (PRD v1.1 traceability, roadmap, risks) |
| `docs/validation` | Engine validation report with runtime evidence |
| `tests/benchmark` | Measured startup/memory scripts used for the baseline |

## Rules that keep the architecture honest

1. **Core decides, shell presents.** Privacy/security/storage decisions live
   in Rust crates. The frontend never holds policy, SQL, or paths.
2. **IPC is the only door.** Add a command in `commands.rs`, register it in
   `lib.rs`, mirror the type in `src/lib/ipc.ts`. Unknown commands are
   rejected by Tauri.
3. **Never hold the TabManager lock across webview creation** — engine
   callbacks fire synchronously during create/destroy (see comment in
   `state.rs`).
4. **No fabricated capabilities.** If the engine (Wry/WebKitGTK) doesn't
   expose something (e.g. download pause, subresource filtering), surface
   an honest error/limitation instead of faking state. Track it in
   `KNOWN_LIMITATIONS.md`.
5. **Private tabs never persist.** `browser-core` excludes them from
   snapshots; history recording also skips them. Keep both guards.
6. **Logs stay redacted**: hostnames/event kinds only, never full URLs,
   bodies, or sensitive headers (PRD 10.8).

## Testing

```bash
cargo test --workspace     # 42 unit/integration tests (domain + storage)
cargo clippy --workspace --all-targets
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop build
```

Runtime validation without a desktop session: the Broadway backend works
for headless runs (`GDK_BACKEND=broadway broadwayd :5`, app on :8085), and
was used to prove navigation/page-load/history/snapshot behavior. Broadway
is a validation tool only — never a product target.

QA automation hook (off by default, never set in production):
`MAGNOA_VALIDATION_TABS=N` (1–10 extra tabs), `MAGNOA_VALIDATION_URL=...`,
`MAGNOA_VALIDATION_PRIVATE=1` (first tab ephemeral),
`MAGNOA_VALIDATION_CYCLES=N` (rapid activate/reload loop),
`MAGNOA_VALIDATION_RESUME_SECS=N` (resume a suspended tab after N s).
Used by `tests/benchmark/validation_bench.py` and the v0.1.1 audits because
Wayland forbids synthetic input from other processes. See
`docs/validation/DESKTOP_VALIDATION_REPORT.md`.

## Adding dependencies

Justify first (PRD/§6 style): needed, maintained, compatible license
(MPL-2.0 codebase; run `cargo metadata` and check the license column
before adding). Regenerate `docs/release/SBOM.cdx.json` and
`THIRD-PARTY-NOTICES.md` when dependencies change.
