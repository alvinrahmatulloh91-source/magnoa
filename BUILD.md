# Building Magnoa

Current target: **Linux (EndeavourOS/Arch reference)**, Tauri 2 + Wry +
WebKitGTK 4.1 (GTK3). Windows/macOS are staged later (see
`docs/planning/DEVELOPMENT_ROADMAP.md`); nothing here claims they work yet.

## Prerequisites (Arch/EndeavourOS)

```bash
# Rust (rustup), Node 20+ with pnpm, and the WebKitGTK 4.1 development stack:
sudo pacman -S --needed base-devel clang pkgconf \
  webkit2gtk-4.1 gtk3 libsoup3 librsvg \
  nodejs npm pnpm
pkg-config --modversion webkit2gtk-4.1   # verified with 2.54.5
```

Other distros: install the equivalents of `webkit2gtk-4.1`, `gtk3`,
`libsoup-3.0`, a C compiler/clang, Rust, Node and pnpm.

## Develop

```bash
# from repository root
pnpm --dir apps/desktop install   # frontend dependencies (once)
cargo test --workspace            # domain/storage unit tests (42 tests)
cargo fmt --all --check
cargo clippy --workspace --all-targets

# run the app (starts Vite on :5173, then the Tauri host):
pnpm --dir apps/desktop tauri dev
```

Debug builds load the shell from the Vite dev server; release builds embed
the production frontend (`apps/desktop/dist`) via Tauri's asset protocol.

## Release binary

> **Important (found in v0.1.1 validation):** a plain `cargo build --release`
> binary has no `custom-protocol` feature, so Tauri puts it in *dev mode*:
> the shell loads from the Vite dev server (`http://localhost:5173`) and
> shows "Could not connect to localhost" without it. For a standalone
> binary use the Tauri CLI, which enables `custom-protocol` and embeds
> the frontend assets:

```bash
pnpm --dir apps/desktop build               # typecheck + production frontend
pnpm --dir apps/desktop tauri build --no-bundle   # standalone target/release/magnoa
./target/release/magnoa
# or simply: cargo build --release -p magnoa && pnpm --dir apps/desktop dev
# in another terminal (dev-mode shell from Vite).
```

Rendering note: on systems where GBM/EGL creation fails, WebKitGTK shows
a blank window (observed on the KDE/Wayland validation host). v0.1.1 sets
`WEBKIT_DISABLE_DMABUF_RENDERER=1` by default (your own env value wins)
to avoid that failure mode — see `docs/validation/DESKTOP_VALIDATION_REPORT.md`.

## AppImage (verified 2026-12-23)

```bash
SOURCE_DATE_EPOCH=1700000000 pnpm --dir apps/desktop tauri build --bundles appimage
# -> target/release/bundle/appimage/Magnoa_0.1.1_amd64.AppImage (~106 MB,
#    bundles WebKitGTK 4.1 libraries; bit-reproducible across rebuilds
#    with a fixed SOURCE_DATE_EPOCH — verified 2026-12-23)
./target/release/bundle/appimage/Magnoa_0.1.1_amd64.AppImage --appimage-extract-and-run
```

The AppImage was smoke-tested headlessly (Broadway backend) and loads pages.
Flatpak/Arch packaging and signing are **not yet implemented** (Phase 4/6
work per the roadmap); do not publish unsigned builds as if they were the
signed release channel described in the PRD (12.3).

## Runtime data

- Profile (SQLite + engine data): `$XDG_DATA_HOME/magnoa/profiles/default`
  (fallback `~/.local/share/...`). Override for tests/CI:
  `MAGNOA_PROFILE_DIR=/path/to/profile`.
- Downloads: `$XDG_DOWNLOAD_DIR` or `~/Downloads`.
- Logs: stderr via `tracing`; set `RUST_LOG=magnoa_lib=debug` for detail.
  Logs never contain page URLs beyond the host, bodies, or headers.
