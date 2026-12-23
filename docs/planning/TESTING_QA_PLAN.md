# Testing & QA Plan

> Baseline: PRD Bab 5.9 (Compatibility Suite), 6.10 (security acceptance),
> 8 (FR/NFR), 9 (benchmark), 10.1 (Rust tests + Playwright), 12.2 (DoD).
> Kaidah: **fitur tidak dinyatakan kompatibel/lintas-platform sebelum diuji
> di platform itu** — kode bersama bukan bukti.

## 1. Lapisan pengujian

| Lapisan | Objek | Alat (PRD) | Catatan kejujuran |
|---|---|---|---|
| Unit (Rust) | Domain tab/window/session/workspace, policy privasi/izin, settings, migrasi, state machine download/permission, serialisasi sesi | Rust tests | Crate murni (PROJECT_STRUCTURE) dapat diuji tanpa GUI |
| Integration | Adapter engine/platform, lifecycle tab-window, isolasi profil+DB, konteks privat, event filter/download/permission, update+rollback | Rust tests + harness spike | Sinyal engine dibuktikan di spike dulu (5.10) |
| End-to-end UI | Navigasi/address/search, tab buka/tutup/pin/urut, restore, bookmark/history/settings, download, privasi/izin, keyboard+a11y | Playwright (PRD Tabel 27) | **Harness E2E di atas Tauri belum terverifikasi** (driver WebDriver untuk Tauri perlu dipilih di spike — R-14). Playwright untuk frontend murni ≠ E2E aplikasi desktop; jangan disamakan |
| Compatibility | Website Compatibility Test Suite v0 (20 situs) tiap build penting | Manual scripted + matrix terbit | Lihat §2 |
| Security | Lihat SECURITY_PRIVACY_PLAN §6/§8 (7 kriteria PRD 6.10) | CI + uji forensik | Forensik privat & update invalid wajib tiap rilis |
| Performance | S1–S7, regression guard >10% | Benchmark plan | Median ≥10 run; environment dibekukan |
| Usability | Tugas dasar pengguna baru tanpa panduan (NFR-07) | Uji internal terpandu | Persona Rina/Dimas/Bagas |
| Regression | Suite unit/integration/E2E + benchmark terjadwal CI | CI pipeline (NFR-09) | PR merah tidak merge |

## 2. Website Compatibility Test Suite (PRD 5.9)

Kategori: general browsing · productivity (Google Workspace/Office Web) ·
developer (GitHub/GitLab/SO) · media (YouTube — codec/DRM terpisah) ·
authentication (OAuth/SSO, sesi bertahan restart) · web apps (SPA React/Vue)
· financial (3 bank mayor ID — ditetapkan saat suite disusun) ·
communication (Discord/WhatsApp Web).

Status per situs — tidak boleh dilembutkan: **Berhasil** · **Berhasil
dengan keterbatasan** · **Gagal** (alur utama tak selesai) · **Belum diuji**.
Matriks diterbitkan di repo per build penting (versi app+engine+OS+tanggal);
komunikasi produk hanya boleh mengutip status teruji. Hasil suite =
input gate CEF (≥15% gagal material tak-termitigasi, ambang diratifikasi).

## 3. Cross-platform matrix

| Platform | Smoke/core | Privasi/keamanan | Kompatibilitas | Performa | Packaging/signing | Klaim "supported" |
|---|---|---|---|---|---|---|
| Linux (MVP) | Wajib sejak Phase 1 | Wajib Phase 3 | Suite v0 sejak spike | S1–S7 Phase 4 | Flatpak/AppImage/Arch Phase 4–6 | Hanya setelah semua kolom lulus |
| Windows | Sebelum klaim apa pun | Adapter tests | Suite di WebView2 | S1–S7 di WebView2 | Signing Windows | Tidak sekarang |
| macOS | Sebelum klaim apa pun | Adapter tests | Suite di WKWebView | S1–S7 di WKWebView | Signing/notarisasi | Tidak sekarang |

Seluruh hasil selalu mencatat versi engine (PRD 5.5): WebKitGTK ≠ WebView2
≠ WKWebView perilakunya, dan benchmark antar-platform tidak dibandingkan
seolah setara.

## 4. Definition of Done & gerbang rilis (PRD 12.2)

Rilis internal: jalan di hardware referensi · benchmark skenario relevan
tercatat · pengujian otomatis lulus · tanpa regresi keamanan/privasi
diketahui · changelog tertulis.
Rilis publik menambah: paket tertandatangani · kebijakan privasi terbit ·
dokumen keamanan tersedia · jalur disclosure berfungsi · jalur rollback
teruji · laporan kompatibilitas terbit dengan keterbatasan jujur.

## 5. QA per fase (ringkas; detail di DEVELOPMENT_ROADMAP)

Spike: bukti capability per baris matrix. Phase 1: smoke tab/navigasi +
build reproduksibel. Phase 2: restore+integrasi DB. Phase 3: privacy
suite + 7 kriteria 6.10. Phase 4: benchmark penuh + packaging smoke.
Phase 5: toolkit lazy-load terukur + usability persona. Phase 6: suite
kompatibilitas penuh diterbitkan, forensik privat, update/rollback,
audit dependensi/SBOM, audit eksternal sebelum tag 1.0.
