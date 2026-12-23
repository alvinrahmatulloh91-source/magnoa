# Feature Implementation Plan

> Prioritas mengikuti PRD apa adanya. Pemetaan kategori perintah planning:
> **P0 = Must** (syarat MVP) · **P1 = Should** (rilis awal publik) ·
> **P2 = Could** · **P3 = Won't v1 / riset masa depan**. Perubahan prioritas
> wajib keputusan terdokumentasi — planning tidak menaikkan/menurunkan
> prioritas PRD secara diam-diam (konflik ditandai, bukan "diperbaiki"
> sepihak; lihat PRD_REQUIREMENTS_MATRIX §7).
>
> Kompleksitas = relatif terhadap tim kecil (S/M/L/XL), estimasi **pra-spike**
> dan wajib diestimasi ulang setelah spike report. Kolom per fitur:
> deskripsi · ID · dependensi · pendekatan · kompleksitas · risiko ·
> acceptance criteria · strategi uji.

## P0 — Critical Foundation (Must)

| Fitur | ID | Dependensi | Pendekatan teknis | Kompl. | Risiko utama | Acceptance criteria | Uji |
|---|---|---|---|---|---|---|---|
| Shell jendela + navigasi + address/search | FR-01/02 | Spike lulus | Tauri host + EngineAdapter; search engine dari settings | L | Multiwebview unstable (D-07) | Buka/tutup/navigasi stabil; build Linux reproduksibel | E2E rokok navigasi |
| Multi-tab buka/tutup/urut/pin + indikator loading | FR-01, US-09* | Shell | TabManager: 1 WebView/tab; suspend=destroy+snapshot | XL | Lifecycle/resize/drag (R-12) | Tab berpindah tanpa kehilangan state tampil | E2E tab lifecycle |
| Session restore (restart+crash) | FR-05, US-09 | Storage, lifecycle | Snapshot + journal kotor/bersih; restore bertahap | L | DB korup saat crash | Sesi pulih utuh; crash tab≠crash app | Crash-recovery test |
| Bookmark + history (SQLite, cari/hapus) | FR-03 | StorageEngine | SQLite per-profil, migrasi berversi | M | Pencampuran dgn web storage engine | Tersimpan konsisten antar restart | Integration + restore |
| Settings dasar (privasi/tampilan/search) | FR-14 | StorageEngine | SettingKV terversi | M | Skema breaking tanpa migrasi | Preferensi persisten per-profil | E2E settings |
| Download manager + safe download | FR-04 | Sinyal engine, SecurityEngine | Antrean/progres/pause-resume di Rust; risk warning | L | Pause/resume tak didukung engine → fallback jujur | Progres jalan; file berisiko diperingatkan; tak auto-run | Integration download |
| Tracker blocking + cookie pihak ketiga + HTTPS-first (default) | FR-06, US-01/02 | PrivacyEngine, content filter | Filter WebKit + policy navigasi; statistik per-situs | XL | Konversi filter; situs rusak (Keputusan D) | Aktif di instalasi bersih; ≥90% sampel uji (KPI P3) | Privacy suite |
| Private browsing ephemeral | FR-07, US-03 | EngineAdapter | Konteks ephemeral per platform; tanpa snapshot persisten | L | Eksposur Wry ephemeral per platform | Nol tulisan disk data browsing (forensik) | Forensic test |
| Clear browsing data per rentang | FR-08 (sebagian P1*) | Storage+engine data | Hapus DB app + data manager engine terjadwal | M | Sisa cache engine | Rentang terhapus terverifikasi | Integration |
| Permission default-deny + revoke | FR-09 | Sinyal permission, SQLite grants | Prompt per-origin via token IPC; simpan keputusan | M | Sinyal tak ada di platform → fitur tak tampil | Semua kategori deny di profil bersih | Permission matrix |
| IPC allowlist + CSP UI + log redaction | NFR-04/05/13, FR-21 | Kontrak 10.4 | Allowlist+validasi tipe; tracing teredaksi | M | Bocor via log/error IPC | Command asing ditolak; log bebas konten browsing | Fuzz IPC + scan log |
| Signed update foundation (verify+rollback) | FR-20, NFR-14 | UpdateEngine, kanal resmi | Signature+checksum wajib sebelum pasang | L | Key custody (Missing #10) | Update invalid ditolak, versi aktif utuh; rollback teruji | Signed/invalid/corrupt test |

\*Prioritas PRD dipertahankan: US-09 P0 tetapi restore penuh bergantung
Phase 2; clear-data per-rentang di FR-08 adalah P1 — yang P0 adalah
penghapusan dasar di Privacy Core Tabel 11. Planning menandai ketegangan
ini, bukan menggabungkannya diam-diam.

## P1 — Core Product (Should)

| Fitur | ID | Dependensi | Pendekatan | Kompl. | Risiko | Acceptance | Uji |
|---|---|---|---|---|---|---|---|
| Privacy dashboard + per-site protection | FR-08, US-02 | PrivacyEngine P0 | Statistik blokir; naik/turun level per origin | M | Angka harus jujur (tak dibesar-besarkan) | Pengguna paham status per situs | E2E + usability |
| DoH (provider dipilih; Quad9 usulan) | Tabel 11 P1 | Networking | Resolver DoH di core; fallback DNS sistem + indikator | M | Provider default = keputusan (D-05) | Query tak ke log; status terlihat di UI | Integration network |
| Tab groups + vertical tabs | FR-12, US-07 | TabManager | State groups di core; dua layout UI | M | Konflik layout vs split | Grup dapat dibuat/collapse/dipulihkan | E2E |
| Split-screen | FR-12 | Multi-WebView stabil | Dua WebView satu window via bounds | L | Multiwebview unstable | Dua panel jalan bersamaan | E2E |
| Workspace (+profiles konteks) | FR-13/16 | Session, Storage | Workspace≠Profile (ARCH §3) | L | Kepemilikan tab ambigu (C-04) | Konteks tersimpan terpisah; profil isolasi data | Isolation E2E |
| Developer toolkit inti: network, JSON, headers, cert | FR-10/11, US-04/05 | Observasi engine | Read-only, masking Authorization/Cookie default, body tak ke disk | XL | Cakupan observasi terbatas engine | Panel tertutup=0 proses (US-06); header sensitif termasker | Resource + integration |
| Backup ekspor/impor | FR-17 | Storage | Format portabel berversi | M | Restore tak teruji = janji kosong | Restore diuji di profil kosong | Restore test |
| i18n ID/EN + aksesibilitas (keyboard/WCAG AA/AT-SPI dasar) | FR-18/19, NFR-11/12 | Frontend shell | Semua string eksternal; kontras+focus indicator | L | AT-SPI hanya Linux; platform lain beda | Audit lulus layar inti | A11y audit |

## P2 — Advanced (Could)

| Fitur | ID | Dependensi | Pendekatan | Kompl. | Risiko/catatan jujur | Uji |
|---|---|---|---|---|---|---|
| Fingerprinting protection | Tabel 11 vs 6.9 (C-01) | Dukungan engine | Reduksi API terekspos via script filter; **tanpa klaim penuh** | L | Prioritas konflik — provisional P2 | Engine capability test |
| Referrer control | Tabel 11 P1* | Policy navigasi | Batasi referrer antar-origin | S | *Tabel 11=P1 tetapi tak masuk MoSCoW Should; perlakukan batas P1/P2, putuskan di ratifikasi | Privacy suite |
| DNS lookup panel | Tabel 18 P2 (US-05 separuh) | Resolver Rust on-demand | Query saat panel dibuka saja; tak ke log | S | Jangan gui ke P1 via US-05 | Unit + integration |
| Developer console (WebKitInspector) | Tabel 18 P2 | Inspector engine | Model keamanan engine; tanpa ekspos API internal | M | Devtools Wry bersyarat platform | Smoke per platform |
| Reading mode + quick notes | Tabel 20 P2 | Frontend+storage | Ekstraksi konten lokal; notes per-workspace | M | Reading mode tetap P2 meski Phase 5 mencantumkannya (C-03) | E2E |
| Sync E2E-opsional | FR-15 P2 | **Desain belum ada** | — | XL | Dilarang setengah jadi; butuh RFC tersendiri | — |

## P3 — Future / Won't v1

- **Engine sendiri / Servo produksi**: riset paralel kecil (PRD 14.2);
  kriteria keluar masuk keputusan A.
- **CEF/Chromium**: hanya bila gate kompatibilitas terpicu (≥15% usulan).
- **Ekstensi**: v1 = modul built-in di atas kontrak IPC; subset
  WebExtension dievaluasi pasca-1.0 berbasis data permintaan (PRD 7.8).
- **AI**: hanya modul opsional on-device/provider pilihan pengguna, tak
  aktif default, tak pernah kirim konten tanpa aksi eksplisit (PRD 7.6).
- **Mobile, akun wajib, telemetry**: di luar scope (Bab 3.5).

## Template per fitur (wajib sebelum tiket implementasi dibuka)

Deskripsi · Requirement ID · Dependensi · Pendekatan teknis · Kompleksitas
(pasca-spike) · Risiko · Acceptance criteria · Strategi uji — sama seperti
kolom tabel di atas, diisi per tiket. Fitur tanpa acceptance criteria yang
dapat diuji tidak masuk fase.
