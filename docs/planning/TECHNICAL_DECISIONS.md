# Technical Decisions & Decision Log

> Keputusan A–F berstatus persis PRD 14.1: **Rekomendasi Final — Menunggu
> Ratifikasi**. Keputusan tidak berlaku sebelum statusnya berubah di
> decision log ("Disetujui — tanggal, PIC"). Planning ini tidak
> meratifikasi apa pun.

## 1. Keputusan besar A–F (PRD Bab 14.1)

| ID | Keputusan | Opsi yang dianalisis | Rekomendasi PRD | Syarat revisi | Status |
|---|---|---|---|---|---|
| A | Engine | Tauri2+WebKitGTK · Rust+CEF · Rust+Servo | Tauri 2 + Wry + WebKitGTK untuk MVP Linux; Servo riset terpisah | Suite: ≥15% situs inti gagal material tak-termitigasi → evaluasi CEF (gate P3→P4) | Menunggu ratifikasi |
| B | Target distribusi | Linux-first · tiga platform sekaligus | Linux dahulu; core platform-agnostic; Windows setelah public beta; macOS menyusul | Riset: target utama di platform lain → percepat porting | Menunggu ratifikasi |
| C | Arah desain | Minimalis premium · developer-oriented · classic | Minimalis premium + developer panel terpisah; opsi familiar sbg pengaturan | Usability gagal tugas dasar → naikkan kefamiliaran default | Menunggu ratifikasi |
| D | Filosofi privasi | Strict-kompatibel · maksimal · bebas-diatur | Strict-by-default kompatibel + per-situs + profil ketat opsional | Pola situs rusak luas → kalibrasi filter, bukan turunkan default | Menunggu ratifikasi |
| E | Lisensi | MPL-2.0 · Apache-2.0/MIT · GPL-3.0 | MPL-2.0 codebase utama; deny-list lisensi via cargo-deny; THIRD-PARTY-NOTICES + SBOM CycloneDX tiap rilis | Strategi distribusi/kebutuhan lisensi khusus → review pra-rilis publik | Menunggu ratifikasi |
| F | Format distribusi Linux | Flatpak · AppImage · Arch/AUR · deb/rpm | Flatpak utama, AppImage portabel, Arch/AUR (EndeavourOS target uji); deb/rpm pasca-1.0 | Runtime WebKitGTK Flatpak bermasalah → pindah prioritas (diverifikasi spike Phase 4) | Menunggu ratifikasi |

Matriks skor engine (PRD Tabel 8, kualitatif, bukan benchmark): Tauri
3,90 · CEF 3,75 · Servo 2,50 — bobot kompatibilitas 30%, resource 20%,
maturity 20%, kecepatan MVP 15%, kompleksitas 10%, risiko strategis 5%.

## 2. Keputusan terbuka yang butuh persetujuan (D-01…D-14)

| ID | Keputusan | Kenapa terbuka | Kapan harus diputus |
|---|---|---|---|
| D-01 | Daftar persis Compatibility Suite v0 (20) + rubrik "gagal material" | PRD menetapkan kategori, bukan daftar final | Sebelum spike |
| D-02 | Ambang CEF final (usulan ≥15% = 3/20) | Usulan PRD, belum diratifikasi | Sebelum spike / ratifikasi A |
| D-03 | Hardware referensi final + versi OS/kernel/WebKitGTK + basis % CPU idle + alat RSS/PSS | PRD 9.5 masih usulan | Sebelum spike |
| D-04 | Ambang RAM 20 tab (NFR-02) + target ukuran paket | Sengaja "baseline dulu" PRD 9.5 | Phase 4, dari baseline |
| D-05 | Sumber filter + konverter→WebKit JSON, provider DoH default, sumber malicious-URL final | Kandidat PRD 6.9; final Phase 3 | Phase 3 (DoH default lebih awal bila UI P1) |
| D-06 | Key custody & rotasi penandatangan update, kanal rilis | PRD mewajibkan verifikasi, bukan pengelolaan kunci | Sebelum rilis bertanda tangan pertama (Phase 6; format channel sejak Phase 4) |
| D-07 | Penerimaan Tauri multiwebview feature `unstable` (+fallback bila tak stabil) | Terverifikasi 2026-12-23: ada tapi unstable | Sebelum Phase 1 |
| D-08 | Generasi API WebKitGTK yang dikunci (GTK3/4.x vs GTK4/6.0; sinyal download pindah ke NetworkSession di 6.0) | Migrasi upstream menghapus API | Spike |
| D-09 | Retensi log (usulan 7 hari) + consent crash report (transport/UX) | NFR-13 "usulan" | Phase 3/6 |
| D-10 | Kebijakan DCO/kontributor + review wajib core | PRD 10.7 arah, belum final | Sebelum kontribusi publik |
| D-11 | Signing/notarisasi Windows & macOS (nanti) | Porting pasca-1.0 Linux | Gerbang porting |
| D-12 | Ruang lingkup "proxy" FR-14 | Disebut PRD tanpa bab rincian | Phase 2 (settings) |
| D-13 | Tooling: generate tipe Rust→TS, mode SQLx, harness E2E desktop (R-14) | PRD menetapkan hasil kontrak, bukan toolnya | Spike/Phase 1–2 |
| D-14 | Konflik prioritas C-01 (fingerprinting P1 vs P2), Referrer P1-tanpa-MoSCoW | Inkonsistensi internal PRD | Ratifikasi |

## 3. Format decision log (wajib untuk setiap keputusan disetujui)

Tanggal · PIC/penyetuju · opsi yang dipertimbangkan · bukti (spike/bench/
suite) · keputusan · konsekuensi · trigger revisi. Perubahan prioritas
fitur, target KPI, dan ambang gate hanya sah melalui log ini.

## 4. Yang TIDAK perlu diputuskan ulang

Sudah diputuskan PRD dan dipertahankan planning: filter format & update
harian ber-checksum (6.9), kredensial tanpa-keystore dimatikan (6.9),
signature wajib-sebelum-pasang (6.9/12.3), DB invalid backup-rebuild
(10.6), mode privat ≠ anonimitas (6.9), tanpa ekstensi v1 (7.8), tanpa
telemetry invasif/akun wajib (3.5/6.5).

## 5. Log engineering v0.1.2

| ID | Problem | Alternatives | Trade-offs / evidence | Migration cost | Recommendation | Status |
|---|---|---|---|---|---|---|
| D-A12 | Missing subresource/request controls may block browser capabilities | Targeted raw WebKit integration; CEF; retain public Tauri/Wry | Raw surface is insufficient for general subresource interception; CEF capability strong but embedding migration substantial; no CEF POC performed | Raw medium/high; CEF high/very high | Retain Tauri/Wry/WebKitGTK; narrow raw spike only if an owner-approved capability is blocked | Pending owner ratification |
| D-A13 | Remote CI evidence | Authorized remote push/run; documented local-only fallback | Checkout has no `.git`/remote/CLI, so only local evidence exists | Low to restore repository metadata; remote authorization external | Do not claim remote pass; run reproducible procedure | Blocked externally |
| D-A14 | Signed update trust | Offline HSM key, threshold ceremony, online signing key | Trust model documented; no updater implementation | Implementation deferred | Approve trust model components before updater | Awaiting D-06 approval |

The D-A12/D-A13/D-A14 entries are not approvals or migrations. Major
architecture changes require explicit owner approval.
