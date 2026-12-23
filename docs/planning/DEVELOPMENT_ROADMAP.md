# Development Roadmap

> Baseline: PRD Bab 5.10 (spike), 12.1 (tabel fase), 12.2 (DoD & strategi
> rilis). Yang mengikat adalah **exit criteria + dependency order**, bukan
> tanggal. Durasi dari PRD ditampilkan sebagai indikatif tim kecil dan
> wajib diestimasi ulang dari spike report; kompleksitas di bawah relatif.
> Fase berikutnya tidak dimulai sebelum exit criteria fase sebelumnya
> terpenuhi dan direview (review publik: termasuk RISK_REGISTER).

## 0. Gerbang pra-implementasi (sebelum Phase 1 penuh)

1. Review PRD v1.1 (Bab 5, 6, 9, 10, 14) — satu sesi terjadwal.
2. Ratifikasi keputusan A–F ke decision log (TECHNICAL_DECISIONS).
3. Susun Compatibility Suite v0 (20 situs) dan bekukan hardware referensi.
4. **Technical spike 2–3 minggu** (PRD 5.10): app Tauri minimal di
   EndeavourOS · multi-tab + biaya per WebView · cookie/ephemeral
   data manager · suite v0 · baseline kasar S1/S2/S6 · sinyal filter/
   download/permission · build CI reproduksibel.
   Deliverable: spike report (jawaban Tabel 9/capability matrix, suite v0,
   baseline, go/no-go per kapabilitas). Spike = bukan kode produksi;
   boleh dibuang.
5. Persetujuan eksplisit pemilik produk untuk mulai Phase 1.
   (Persetujuan planning ≠ persetujuan coding.)

## 1. Peta fase PRD ↔ tahap rilis

| Fase PRD | Fokus | Tahap rilis (PRD 12.2) |
|---|---|---|
| Phase 1 Foundation | Shell, window, address bar, multi-tab dasar | MVP internal (tester tim) mulai |
| Phase 2 Browser Core | History/bookmark/download/sesi/SQLite/settings | MVP internal |
| Phase 3 Privacy & Security | Privacy Core P0, izin, privat, security testing | MVP internal → **gate CEF di akhir fase** |
| Phase 4 Performance | Suspension, optimasi, benchmark S1–S7, packaging spike | Alpha (pengguna awal terpilih) |
| Phase 5 Productivity | Developer toolkit, workspace, split, shortcuts (reading mode hanya bila kapasitas — C-03) | Private beta |
| Phase 6 Public Release | Packaging Linux final, update, crash opt-in, docs, audit; **lalu** porting Windows→macOS | Public beta Linux → 1.0 Linux → porting |

## 2. Per fase: objective, scope, dependensi, deliverable, exit, uji, risiko

### Phase 1 — Foundation (indikatif 4–6 mgg; kompleksitas L)
- Scope: jendela, navigasi, address bar, multi-tab dasar, CI.
- Dependensi: spike lulus + ratifikasi A/B + D-07 (unstable multiwebview).
- Exit: tab buka/tutup/navigasi stabil; build Linux reproduksibel; CI jalan.
- Uji: unit domain tab + E2E smoke. Risiko: lifecycle WebView (R-12).

### Phase 2 — Browser Core (6–8 mgg; L)
- Scope: history, bookmark, download manager, session management,
  SQLite/SQLx+migrasi, settings.
- Dependensi: Phase 1 exit.
- Exit: data konsisten; restart memulihkan sesi; pengujian integrasi lulus.
- Uji: integration DB/restore, crash-recovery. Risiko: DB korup (strategi backup-rebuild PRD 10.6 diuji).

### Phase 3 — Privacy & Security (6–8 mgg; XL) + gate CEF
- Scope: tracker protection, cookie management, HTTPS-first, permissions,
  private sessions, malicious-URL (sumber final), security testing.
- Dependensi: Phase 2; D-05 (filter/DoH/URL sources).
- Exit: Privacy Core P0 aktif default; privacy suite lulus; audit
  dependensi bersih; **gate**: bila ≥15% situs inti gagal material tak
  termitigasi (ambang teratifikasi) → evaluasi CEF diaktifkan.
- Uji: 7 kriteria PRD 6.10, forensik privat awal. Risiko: konversi filter, kompatibilitas (R-01, R-06).

### Phase 4 — Performance (4–6 mgg; L) + packaging spike
- Scope: tab suspension, memory-aware, startup optimization, profiling,
  benchmark S1–S7, packaging spike Flatpak/AppImage.
- Dependensi: Phase 3; metodologi dibekukan.
- Exit: KPI diukur+direview; baseline tercatat, target internal disetujui/
  direvisi terdokumentasi; artefak uji dapat dipasang.
- Uji: benchmark penuh RSS+PSS, regression guard. Risiko: target RAM
  tak tercapai karena engine (R-04).

### Phase 5 — Productivity (6–8 mgg; XL)
- Scope: developer toolkit (lazy), workspace, split-screen, keyboard
  shortcuts; reading mode/quick notes hanya bila gate kapasitas lolos.
- Dependensi: Phase 4 (fondasi stabil dulu, Bab 4.3).
- Exit: toolkit lazy terverifikasi (US-06); persona Dimas & Bagas dapat
  menyelesaikan alur kuncinya; FR-16/17/18/19 P1 terpenuhi.
- Uji: resource test, usability, a11y/i18n audit. Risiko: scope creep P2 (R-03).

### Phase 6 — Public Release (4–6 mgg; L) lalu porting
- Scope: packaging Linux final bertanda tangan, update+rollback, crash
  reporting opt-in, dokumentasi & kebijakan privasi, audit keamanan
  eksternal, SBOM/notices.
- Dependensi: Phase 5 exit; D-06/D-09/D-10 (signing, consent, retention).
- Exit: rilis publik pertama bertanda tangan; audit selesai; docs+privasi
  terbit; laporan kompatibilitas diterbitkan.
- Setelah 1.0 Linux: porting Windows, lalu macOS — masing-masing gerbang
  adapter/uji/signing sendiri (tidak ada klaim supported sebelum lulus).

## 3. Urutan dependensi keras

Suite v0 + hardware freeze → spike → ratifikasi → P1 shell/tab →
storage/sesi → privasi P0 → gate CEF → benchmark/packaging → P1
produktivitas → audit/release Linux → porting.
Paralel yang diperbolehkan: riset Servo skala kecil (kriteria sendiri,
tak memblokir MVP — PRD 14.2).

## 4. Kebijakan roadmap

Perubahan scope antar-fase = keputusan terdokumentasi (R-03). Patch
keamanan tidak menunggu rilis fitur (NFR-14, ≤14 hari). Tidak ada fitur
eksperimental aktif default tanpa label (PRD 12.2).

## 5. v0.1.2 milestone status (2026-12-23)

This milestone establishes confidence evidence; it does not authorize the
next feature phase or engine migration.

- Local Rust fmt/clippy/tests/audit/release/AppImage checks completed.
- Remote CI evidence is blocked because the supplied checkout lacks Git
  metadata, remote, and forge CLI authorization.
- Desktop Wayland smoke launch is proven locally; interactive desktop
  scenarios and native X11 remain pending/blocked.
- Compatibility suite v0 is defined, but broad compatibility is not claimed.
- Engine comparison completed at evidence/architecture level; CEF POC
  remains optional and not required for the recommendation.
- PSS measurements are analyzed with unsupported-cause cautions.
- Signed-update trust model is documented; updater is not implemented.

Do not begin the next milestone or major migration until owner review.
