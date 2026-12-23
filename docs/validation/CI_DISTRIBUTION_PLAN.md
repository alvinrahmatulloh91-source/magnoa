# CI & Distribution Plan — v0.1.1 (Priority E)

## Implemented: `.github/workflows/ci.yml`

Four jobs, mirroring exactly the commands verified locally this milestone:

| Job | Steps | Locally verified equivalent |
|---|---|---|
| `rust` | fmt `--check`, clippy `-D warnings`, `cargo test --workspace --locked` (apt: webkit2gtk-4.1/gtk3/libsoup-3.0 dev packages) | All three ran clean locally (44 tests, 0 clippy warnings) |
| `audit` | `cargo install --locked cargo-audit` → `cargo audit` (fails on vulnerabilities) | **Not run locally** (cargo-audit binary not installed in this environment; do not claim a pass). First remote CI run is the evidence. |
| `frontend` | pnpm 10 + Node 22, frozen install, `typecheck`, production `build` | Ran clean locally |
| `appimage` | Tauri CLI build with `SOURCE_DATE_EPOCH=1700000000`, artifact upload (14 d) | Built locally twice, bit-identical (below) |

Workflow YAML validated locally (parse check). It has **not** yet run on a
remote forge — first push is the true test; treat any red job as a finding,
not a formality.

## AppImage reproducibility (verified locally)

Two consecutive `SOURCE_DATE_EPOCH=1700000000 pnpm tauri build --bundles appimage`
builds produced **identical** SHA-256:
`e8f16efe7a609259cf5eb58b05a2a3b2dd9e27f57d1100730d2ead46a9fe18a9`
(105.63 MiB). The resulting AppImage was smoke-run standalone (no Vite):
full shell rendered on KDE/Wayland. Caveat: reproducibility was verified
for back-to-back builds on one machine/toolchain; cross-machine
reproducibility (compiler/librust version drift, linuxdeploy downloads)
is not claimed.

## Flatpak feasibility (plan only — not implemented, not verified)

No Flatpak artifact exists yet. Before writing a manifest, a spike must
verify (in order):
1. A maintained runtime containing **webkit2gtk-4.1** (GTK3 generation the
   app is built against) — freedesktop vs GNOME runtime contents differ
   across versions; do not assume.
2. Bubblewrap sandbox interplay: the app spawns WebKit subprocesses and
   needs D-Bus (notifications/permissions), GPU/DMABUF access (note the
   F1 workaround), and Downloads-folder access via portals or explicit
   filesystem permissions. Each needs a tested permission, not a guess.
3. `flatpak-builder` manifest + `flatpak remote-lint`, then runtime
   validation identical to the desktop report checklist.

## Signed updates — explicitly NOT introduced

Per instructions, no update mechanism was added. Prerequisites before any
implementation: documented trust model (single signing key vs threshold),
key custody/rotation/revocation, signature+checksum verification before
install, rollback to previous signed version, and a failure-mode design
(invalid signature ⇒ keep running current version). PRD 12.3 already
specifies the required behavior; the open decisions are D-06 (key
custody) in `docs/planning/TECHNICAL_DECISIONS.md`. Current artifacts are
unsigned developer builds and must be labeled as such.

## Recommended sequence

1. Push → first CI run; fix whatever it reveals (expected risk points:
   apt package names on ubuntu-24.04, cargo-audit install time).
2. SBOM regen in CI on release tags (script in
   `docs/release/` generation notes; currently generated locally from
   `cargo metadata` — full resolve graph incl. other platforms, 400
   components; refine to target-filtered graph later).
3. Flatpak spike (runtime contents check first).
4. Signed-update design review (D-06) before any updater code.
