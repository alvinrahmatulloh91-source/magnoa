# PRD Requirement Summary & Traceability Matrix

> Baseline: PRD v1.1. Seluruh requirement dipetakan **tanpa menghilangkan**
> item PRD. Kolom "Validasi" menunjuk dokumen planning pengujian terkait.
> Status: **Fakta PRD** untuk isi requirement; kolom arsitektur adalah
> **Rekomendasi planning** yang masih harus lolos spike PRD 5.10.

## 1. Functional Requirements (PRD Tabel 22) — lengkap

| ID | Kategori | Requirement (ringkas) | Prio | Komponen arsitektur | Validasi |
|---|---|---|---|---|---|
| FR-01 | Tabs | Multi-tab buka/tutup/urutkan/pin + pulih sesi | P0 | TabManager, EngineAdapter, SessionManager | E2E tab lifecycle (TESTING_QA_PLAN) |
| FR-02 | Navigasi | Address bar URL/pencarian; search engine dapat diganti | P0 | BrowserCore, Settings | E2E navigasi |
| FR-03 | Data | Bookmark+history di SQLite lokal, dapat dicari/dihapus | P0 | StorageEngine (migrasi) | Unit/integration + restore test |
| FR-04 | Download | Progres, paus/resume, peringatan tipe berisiko | P0 | DownloadManager, engine download signal | Integration + safety test |
| FR-05 | Sesi | Restore tab/grup setelah restart/crash | P0 | SessionManager, journal/lock | Crash-recovery test |
| FR-06 | Privasi | Tracker blocking, cookie pihak ketiga, HTTPS-first aktif default | P0 | PrivacyEngine, content filter | Privacy suite |
| FR-07 | Privasi | Jendela privat terisolasi; tidak menulis data browsing ke disk | P0 | Engine ephemeral context | Uji forensik disk (6.10) |
| FR-08 | Privasi | Proteksi per-situs; hapus data per rentang waktu | P1 | PrivacyEngine, SitePolicy | Privacy suite |
| FR-09 | Izin | Kamera/mikrofon/lokasi/notifikasi default-deny, dapat dicabut | P0 | SecurityEngine, permission signal | Permission matrix |
| FR-10 | Devtools | Toolkit dapat dibuka/ditutup; tidak memuat proses saat tertutup | P1 | DeveloperTools (lazy) | Resource test US-06 |
| FR-11 | Devtools | Network inspector: method/status/header/body per tab | P1 | Engine observation + Rust tools | Integration, masker header |
| FR-12 | Produktivitas | Tab groups, vertical tabs, split-screen tidak saling mengganggu | P1 | TabManager, WindowManager | E2E |
| FR-13 | Produktivitas | Workspace menyimpan konteks tab, dapat dipulihkan | P1 | SessionManager, Workspace | E2E |
| FR-14 | Pengaturan | Settings: privasi, tampilan dark/light, search engine, proxy/DoH | P0 | SettingsEngine | E2E settings |
| FR-15 | Sinkron | Sinkronisasi opsional antar-perangkat, terenkripsi E2E | P2 | **Belum dirancang** (lihat Missing) | — (pasca-v1 design) |
| FR-16 | Profil | Multi-profile penuh (storage, sesi, pengaturan terpisah) | P1 | Profile root (Tabel 29) | Isolation test |
| FR-17 | Backup | Ekspor/impor bookmark+pengaturan portabel; pemulihan diuji | P1 | StorageEngine | Restore test wajib |
| FR-18 | Lokalisasi | UI Indonesia + Inggris, preferensi tersimpan lokal | P1 | Frontend i18n | Audit i18n (NFR-12) |
| FR-19 | Aksesibilitas | Keyboard penuh, kontras WCAG AA, screen-reader dasar | P1 | Frontend + AT-SPI | Audit a11y per rilis |
| FR-20 | Update | Cek update otomatis + verifikasi signature; gagal tidak merusak versi aktif (rollback) | P0 | UpdateEngine | Test signed/invalid/corrupt |
| FR-21 | Diagnostik | Log lokal tanpa konten browsing; ekspor manual pengguna | P1 | Observability (tracing) | Scan isi log (6.10) |

## 2. Non-Functional Requirements (PRD Tabel 23) — lengkap

| ID | Aspek | Target/isi | Status target | Verifikasi |
|---|---|---|---|---|
| NFR-01 | Performa | Startup dingin ≤ 3 dtk (hardware referensi) | Target awal — direvisi data Phase 4 | Benchmark S1 |
| NFR-02 | Performa | RAM 20 tab di bawah ambang internal | **Ambang belum ditetapkan** | Benchmark S3–S4 |
| NFR-03 | Performa | CPU idle ≤ 2% rata-rata 5 menit | Target awal | Benchmark S6 |
| NFR-04 | Keamanan | Core Rust tanpa `unsafe` tak terdokumentasi; audit dependensi tanpa critical | Mengikat per PR | CI cargo-audit/deny |
| NFR-05 | Privasi | Tidak ada data browsing keluar perangkat secara default | Mengikat | Inspeksi trafik + review kode |
| NFR-06 | Keandalan | Crash < 1% sesi (beta internal) | Target kerja | Crash opt-in/laporan tester |
| NFR-07 | Usability | Pengguna baru menyelesaikan tugas dasar tanpa panduan | Mengikat (kualitatif) | Uji usability internal |
| NFR-08 | Portabilitas | Core Rust + UI tanpa asumsi platform | Prinsip arsitektur | Review + CI lintas-OS |
| NFR-09 | Pemeliharaan | Modul per-crate; unit/integration di CI tiap PR | Mengikat | CI pipeline |
| NFR-10 | Distribusi | Paket Linux (minimal satu dari deb/rpm/Flatpak/AppImage), update bertanda tangan | Dibaca bersama Keputusan F: Flatpak utama, deb/rpm pasca-1.0 | Pengujian packaging Phase 6 |
| NFR-11 | Aksesibilitas | Audit kontras + keyboard lulus layar inti | Mengikat | Audit per rilis |
| NFR-12 | Lokalisasi | Semua string UI eksternal (i18n), tanpa hardcode | Mengikat | Review kode + build i18n |
| NFR-13 | Privasi diagnostik | Log bebas konten browsing; retensi usulan 7 hari; crash opt-in tanpa URL default | "Usulan" — ratifikasi di TECHNICAL_DECISIONS | Inspeksi log |
| NFR-14 | Patch keamanan | Advisory engine ditindaklanjuti rilis patch ≤ 14 hari | Target kerja | Catatan respons CVE |

## 3. User Stories (PRD Tabel 5) & fitur induk

| ID | Persona | Story (inti) | AC kunci | Prio |
|---|---|---|---|---|
| US-01 | Rina | Tracker aktif tanpa pengaturan apa pun | Blocking + kontrol cookie aktif default; indicator tampil | P0 |
| US-02 | Rina | Tahu situs yang diblokir & alasannya | Dashboard statistik per situs; exception per-situs | P0 |
| US-03 | Rina | Jendela privat sekali klik | Sesi privat terisolasi; tidak menulis ke disk | P0 |
| US-04 | Dimas | Request/response per tab tanpa tool eksternal | Method/status/header/body, dapat difilter | P1 |
| US-05 | Dimas | Cert viewer + DNS lookup dari browser | Issuer/validity/SAN; record utama | P1* |
| US-06 | Dimas | Modul developer tidak memakan RAM saat tak dipakai | Tidak berjalan sebelum dibuka; terverifikasi benchmark | P0 |
| US-07 | Bagas | Tab groups + workspace | Dibuat, dinamai, disimpan, dipulihkan | P1 |
| US-08 | Bagas | Tab non-aktif ditangguhkan otomatis | Memori turun terukur di benchmark | P1 |
| US-09 | Bagas | Sesi pulih utuh setelah tutup/crash | Tab+grup kembali seperti sebelumnya | P0 |

\*US-05 menggabungkan cert viewer (P1, Tabel 18) dan DNS lookup (**P2**,
Tabel 18) — prioritas story tidak boleh menaikkan DNS lookup menjadi P1
tanpa keputusan terdokumentasi. Lihat Konflik C-05.

## 4. Privacy Core & Security Core (PRD Tabel 11 & Bab 6.3)

Privacy Core P0 (aktif default): Tracker Blocking, Third-party Cookie Control,
HTTPS-First, Private Browsing, Clear Browsing Data, Permission Control.
P1: Fingerprinting Protection (**konflik prioritas — C-01**), DNS Privacy,
Referrer Control.

Security Core 10 item (1–5 engine/proses, 6–10 aplikasi/distribusi): site
isolation sebatas engine · sandboxed rendering · certificate validation ketat ·
safe download · malicious URL protection · strict permission · secure storage
via keystore OS · automatic signed updates · CSP UI internal · tanpa akses
filesystem bagi website (di luar alur download/upload yang diizinkan pengguna).

Spesifikasi teknis mengikat per fitur ada di PRD Tabel 15 — diringkas dan
dipertajam di `SECURITY_PRIVACY_PLAN.md`.

## 5. Ringkasan traceability

Setiap FR/NFR di atas harus dapat ditelusur ke: (a) komponen arsitektur
(`ARCHITECTURE_DESIGN.md`), (b) fase roadmap (`DEVELOPMENT_ROADMAP.md`),
(c) kasus uji (`TESTING_QA_PLAN.md`), (d) bukti benchmark bila terkait
(`PERFORMANCE_BENCHMARK_PLAN.md`). Requirement tanpa rantai ini tidak boleh
dinyatakan selesai pada Definition of Done rilis (PRD 12.2).

## 6. Missing requirements (belum ditetapkan PRD — butuh keputusan/spike)

Koreksi atas draft planning sebelumnya: beberapa item yang dulu dicatat
"missing" **sebenarnya sudah diputuskan PRD** (fallback kredensial plaintext
ditolak, PRD 6.9; penanganan DB invalid = backup lalu rebuild, PRD 10.6;
rantai update ditandatangani, PRD 12.3). Yang benar-benar masih terbuka:

1. Daftar persis Compatibility Suite v0 (20 situs inti) + rubrik "gagal
   material" + ambang CEF final (usulan ≥15% = 3/20, PRD 5.6/5.9).
2. Konfigurasi hardware referensi final + versi OS/kernel/WebKitGTK yang
   dibekukan (PRD 9.5 bersifat usulan).
3. Ambang absolut RAM 20 tab (NFR-02) dan target ukuran paket (KPI Tabel 25).
4. Pipeline konversi daftar filter (EasyPrivacy dkk.) → format WebKit
   (JSON rule set Safari) termasuk lisensi daftar dan kepercayaan repo filter.
5. Sumber malicious-URL final (PRD: ditetapkan Phase 3) dan provider DoH
   default final (usulan Quad9, PRD 6.9).
6. Semantik error/retry/idempotency kontrak IPC (PRD 10.4 menetapkan bentuk
   kontrak dan allowlist, bukan semantik kegagalan).
7. Ruang lingkup "proxy" pada FR-14 — tidak ada bab PRD yang merincinya.
8. Protokol sinkronisasi E2E (FR-15/P2): format, discovery, konflik.
9. Transport & UX persetujuan crash report (FR-21/NFR-13 menetapkan
   prinsipnya, bukan alurnya).
10. Kebijakan key custody & rotasi kunci penandatangan update (PRD menetapkan
    *wajib verifikasi*, bukan pengelolaan kuncinya).
11. Credential storage di lingkungan tanpa Secret Service (keputusan
    "fitur dimatikan" sudah ada; perilaku UI-nya belum).
12. Status password manager/autofill/print/PDF — tidak ada FR; planning
    menyatakan **tidak dijanjikan** sampai keputusan baru (diam-diam
    mewarisi perilaku engine adalah risiko klaim).
13. Format portabel ekspor/impor FR-17 (hanya "berversi" yang ditetapkan).
14. Migrasi data antar-perfil/profil ulang dan batasan ukuran DB.

## 7. Requirement conflicts

Konflik **di dalam PRD v1.1** (planning tidak boleh menyelesaikan sepihak):

| ID | Konflik | Bukti PRD | Sikap planning |
|---|---|---|---|
| C-01 | Fingerprinting P1 vs P2 | Tabel 11 = P1; Bab 6.9 = "Diposisikan P2"; MoSCoW Could | Diperlakukan **P2 provisional**; butuh ratifikasi |
| C-02 | DoH P1 vs settings P0 | Tabel 11/MoSCoW = P1/Should; FR-14 (P0) memuat DoH | UI settings P0; kapabilitas DoH P1 mengikuti MoSCoW |
| C-03 | Reading mode P2 di Phase 5 | Tabel 20 = P2; roadmap Phase 5 mencantumkannya | Boleh di Phase 5 bila kapasitas ada; **tidak** menjadi exit criteria |
| C-04 | Workspace vs Profile vs Window | Tabel 16/20, FR-13/16, Tabel 29 ("Tab milik Window dan Workspace") | Tiga konsep dipisah eksplisit di ARCHITECTURE_DESIGN; kepemilikan tab di spike |
| C-05 | US-05 P1 memuat DNS P2 | Tabel 5 vs Tabel 18 | Cert viewer P1; DNS lookup P2 (lihat §3) |
| C-06 | Target angka vs "baseline dulu" | NFR-01/03 + KPI ≤300 MB vs Bab 9.5 "target kemudian" | Semua angka = **target awal tidak mengikat** sampai baseline Phase 4 |
| C-07 | Linux-first vs Phase 6 memuat porting | Keputusan B vs Tabel 33 Phase 6 | Urutan: public beta Linux → 1.0 Linux → porting; klaim per platform setelah uji platform |

Konflik **trade-off produk** (bukan inkonsistensi teks): strict-default vs
kompatibilitas situs (Keputusan D menengahi via exception per-situs);
ringan vs luasnya cakupan P0–P2 (R-03/R-08); tanpa ekstensi vs ekspektasi
pengguna (R-02); mode privat melindungi disk lokal, **bukan** anonimitas
dari ISP/situs (Bab 6.9).

## 8. Technical dependencies (urutan keras)

Compatibility Suite v0 + hardware referensi dibekukan → **spike 2–3 minggu**
(PRD 5.10) → ratifikasi A–F → Phase 1 (shell/tab) → Phase 2 (storage/sesi) →
Phase 3 (privasi P0; gate CEF di akhir fase) → Phase 4 (performa + packaging
spike) → Phase 5 (P1 produktivitas/developer) → Phase 6 (rilis publik) →
porting. Detail: `DEVELOPMENT_ROADMAP.md`.

## 9. Status implementasi v0.1.0 (2026-12-23, Execution Phase)

Bukti: `docs/validation/ENGINE_VALIDATION_REPORT.md` (runtime headless
Broadway; sesi desktop terkunci saat validasi).

| Area | Status | Catatan jujur |
|---|---|---|
| FR-01/02/05 tabs, navigasi, restore | **Implemented** (multi-tab interaktif pending QA sesi terbuka) | Single-tab runtime terbukti; jalur create identik per tab |
| FR-03 bookmark/history SQLite | Implemented | History terbukti runtime; backup FR-17 storage-level teruji unit (UI ekspor belum) |
| FR-04 download | **Partial** | Pause/resume & progres tak diekspos engine (error jujur) |
| FR-06/07 privasi P0 | Partial | Blocking level-navigasi + list bawaan; subresource filter D-05 pending. Private: snapshot/history exclusion implemented; forensik disk belum |
| FR-08/09 per-situs & izin | Partial | Policy+UI implemented; permission flow deny-first (handler sinkron tak bisa menunggu UI) |
| FR-10/11 developer | Partial | Inspector debug-only; network/cert tak diekspos engine; DNS/JSON bekerja |
| FR-12/13/16 produktivitas/profil | Partial | Groups/workspace domain teruji unit; UI groups/workspace belum |
| FR-14/18/19 settings/i18n/a11y | Partial | Settings bekerja; i18n katalog & audit WCAG/AT-SPI pending |
| FR-15 sync | Deferred (desain belum ada) | — |
| FR-20/21 update & diagnostik | Partial | Log teredaksi implemented; update signing/rollback channel belum (desain PRD 12.3) |
| NFR-01/03 startup/CPU | Terukur sebagian | Startup median 0.385s (lokal/Broadway); CPU idle S6 belum diukur |
| NFR-02 RAM 20 tab | **Blocked definisi** | KPI RSS ≤300MB tak tercapai secara definisi (RSS 912MB vs PSS 309MB, 1 tab) — rekomendasi: definisi ulang ke PSS |
| Compatibility Suite v0 | **Belum disusun** | Daftar 20 situs (D-01) belum diratifikasi; belum ada klaim kompatibilitas apa pun |
