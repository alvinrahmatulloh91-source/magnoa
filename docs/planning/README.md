# Magnoa Planning — Blueprint Engineering

Baseline: `PRD_Magnoa_v1.1.docx` (v1.1, 23 Desember 2026). Status:
**draft planning ter-review terhadap PRD, menunggu verifikasi spike &
ratifikasi keputusan A–F**. Belum ada kode aplikasi, inisialisasi proyek,
atau instalasi dependency. Planning selesai ≠ izin coding.

## Konvensi status (dipakai semua dokumen)

- **Fakta PRD** — dinyatakan eksplisit di PRD v1.1 (dirujuk per bab/tabel).
- **Terverifikasi eksternal** — dicocokkan ke dokumentasi resmi,
  tanggal 2026-12-23 (sumber di `TECHNICAL_FEASIBILITY.md` §6).
- **Asumsi / Rekomendasi** — usulan planning; belum dibuktikan.
- **Pending validation** — wajib dijawab spike (PRD 5.10) atau keputusan
  `TECHNICAL_DECISIONS.md` (D-01…D-14) sebelum dikunci.

## Deliverable (13 file wajib + index ini)

| # | Dokumen | Isi (setelah revisi) |
|---|---|---|
| 1 | [PRODUCT_UNDERSTANDING.md](PRODUCT_UNDERSTANDING.md) | Masalah, posisi, pilar, persona, tujuan, non-tujuan |
| 2 | [PRD_REQUIREMENTS_MATRIX.md](PRD_REQUIREMENTS_MATRIX.md) | RTM lengkap FR-01–21, NFR-01–14, US-01–09; missing; konflik C-01…C-07; dependensi |
| 3 | [TECHNICAL_FEASIBILITY.md](TECHNICAL_FEASIBILITY.md) | Capability matrix 3 platform + status enum; evaluasi Rust/CEF/Servo; sumber resmi 2026-12-23 |
| 4 | [ARCHITECTURE_DESIGN.md](ARCHITECTURE_DESIGN.md) | Tanggung jawab komponen, IPC, lifecycle, data model, composer profile/workspace |
| 5 | [SYSTEM_DIAGRAMS.md](SYSTEM_DIAGRAMS.md) | 8 diagram Mermaid: arsitektur, trust, tab/app lifecycle, isolasi, permission, update, download |
| 6 | [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) | Monorepo 5-crate PRD (koreksi atas 9-crate draft lama), batas akses, CI/CD |
| 7 | [FEATURE_IMPLEMENTATION_PLAN.md](FEATURE_IMPLEMENTATION_PLAN.md) | Per-fitur P0/P1/P2/P3: ID, dependensi, pendekatan, kompleksitas pra-spike, risiko, AC, uji |
| 8 | [SECURITY_PRIVACY_PLAN.md](SECURITY_PRIVACY_PLAN.md) | Threat model PRD 6.8, trust boundary, spesifikasi Tabel 15, acceptance 6.10, disclosure |
| 9 | [PERFORMANCE_BENCHMARK_PLAN.md](PERFORMANCE_BENCHMARK_PLAN.md) | S1–S7, definisi metrik Tabel 26, RSS+PSS, median ≥10×, target provisional |
| 10 | [TESTING_QA_PLAN.md](TESTING_QA_PLAN.md) | Unit/integration/E2E/compat/security/perf/usability; cross-platform matrix; DoD |
| 11 | [DEVELOPMENT_ROADMAP.md](DEVELOPMENT_ROADMAP.md) | Spike → Phase 1–6 PRD ↔ MVP→1.0→porting; exit criteria; gate CEF; dependency order |
| 12 | [TECHNICAL_DECISIONS.md](TECHNICAL_DECISIONS.md) | Keputusan A–F (menunggu ratifikasi) + D-01…D-14 + format decision log |
| 13 | [RISK_REGISTER.md](RISK_REGISTER.md) | R-01…R-11 persis PRD + R-12…R-15 temuan planning; review per gate |

## Koreksi penting revisi planning ini

1. ID risiko dikembalikan persis PRD (draft lama menggeser makna R-01…R-11).
2. "Missing requirements" dibersihkan: item yang sudah diputuskan PRD
   (fallback kredensial, DB rebuild, rantai update) dipindah ke "sudah
   diputuskan"; yang tersisa benar-benar terbuka (PRD_REQUIREMENTS_MATRIX §6).
3. Multi-WebView Tauri terverifikasi ada **di belakang feature `unstable`**
   — bukan "tidak tersedia" dan bukan "stabil" (TECHNICAL_FEASIBILITY §1).
4. Struktur crate kembali ke 5 crate PRD; tambahan draft lama diturunkan
   jadi modul sampai ada bukti batas (PROJECT_STRUCTURE §1).
5. Konflik internal PRD ditandai C-01…C-07, tidak diselesaikan sepihak.

## Stop condition

Setelah index ini: **BERHENTI — tidak ada coding.** Berikutnya hanya
setelah persetujuan eksplisit pemilik produk: (1) ratifikasi A–F + D-01…,
(2) technical spike 2–3 minggu. Lihat ringkasan final review pada
pesan penyerahan planning.
