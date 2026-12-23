# Magnoa

Magnoa adalah browser desktop independen berbasis Rust yang dirancang dengan
prioritas **privacy, security, lightweight performance, dan productivity**.

**Built with Rust. Designed for everyone.**

## Status implementasi (v0.1.2, 23 Desember 2026 — validation & decisions)

Browser Linux yang **benar-benar berjalan**: shell React + core Rust
(Tauri 2 / Wry / WebKitGTK), multi-tab, navigasi, bookmark/history,
download dengan penilaian risiko, Privacy Center, izin default-deny,
private tabs, session restore, tab suspension, dan AppImage.

Batas jujurnya tercatat di [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) —
misalnya pause/resume download dan pemblokiran tracker level-subresource
belum diekspos engine, DevTools release masih gated, Windows/macOS belum
dibangun, dan build belum ditandatangani.

- [PRD Magnoa v1.1](PRD_Magnoa_v1.1.docx) — baseline produk
- [Planning blueprint](docs/planning/README.md) — arsitektur, roadmap, risiko
- [Engine validation report](docs/validation/ENGINE_VALIDATION_REPORT.md) — bukti runtime & benchmark
- [v0.1.2 validation index](docs/planning/UPDATED_ROADMAP.md) — CI/desktop/compatibility/performance milestones
- [Signed update trust model](docs/security/SIGNED_UPDATE_TRUST_MODEL.md) — D-06 design only; no updater implemented
- [BUILD.md](BUILD.md) · [DEVELOPMENT.md](DEVELOPMENT.md) · [ARCHITECTURE.md](ARCHITECTURE.md) · [SECURITY.md](SECURITY.md)

## Build & jalankan

```bash
sudo pacman -S --needed base-devel clang pkgconf webkit2gtk-4.1 gtk3 libsoup3 librsvg nodejs npm pnpm
pnpm --dir apps/desktop install
cargo test --workspace

pnpm --dir apps/desktop tauri dev     # development
pnpm --dir apps/desktop exec tauri build --bundles appimage   # AppImage verified
./target/release/bundle/appimage/Magnoa_0.1.1_amd64.AppImage
```

Lisensi kode utama: MPL-2.0 ([LICENSE](LICENSE)); SBOM & notices di
[docs/release](docs/release/THIRD-PARTY-NOTICES.md).
