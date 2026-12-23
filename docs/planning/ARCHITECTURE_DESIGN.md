# Architecture Design — Konseptual (tanpa kode)

> Baseline: PRD Bab 5, 6, 10. Dokumen ini menetapkan tanggung jawab dan
> batas komponen sebelum implementasi disetujui. Diagram ada di
> `SYSTEM_DIAGRAMS.md`.

## 1. Prinsip yang tidak dapat dinegosiasi

1. **Rust memegang keputusan sensitif** — policy privasi/keamanan, storage,
   lifecycle, permission, update. Frontend adalah lapisan presentasi +
   intent, semi-terpercaya (PRD 10.2, Tabel 13).
2. **Satu jalur frontend↔core**: IPC command/event allowlist, tervalidasi
   tipe, berversi (PRD 10.4). Frontend tidak pernah menerima SQL, path
   bebas, atau HTML mentah dari/ke core.
3. **Engine adalah platform adapter**, bukan domain: perbedaan
   WebKitGTK/WebView2/WKWebView diisolasi di balik batas platform.
   Fitur yang hilang di platform dinyatakan hilang — tidak di-emulasi
   frontend (PRD 5.8).
4. **Data aplikasi ≠ data website**: SQLite Magnoa terpisah dari cookie/
   cache/site-data yang disimpan engine per-profil/per-context (PRD 10.5).
5. **Privasi siap sebelum konten pertama** (lifecycle startup, PRD Tabel 30).
6. **Secara default aman**: permission default-deny; kredensial tanpa
   keystore OS → fitur dimatikan, bukan plaintext (PRD 6.9).

## 2. Komponen dan tanggung jawab

| Komponen | Tanggung jawab | Memegang keputusan sensitif? | Bergantung pada |
|---|---|---|---|
| ApplicationController | Startup/shutdown state machine, komposisi subsistem, koordinasi crash | Ya (urutan startup) | Semua manager |
| WindowManager | Lifecycle window native; drag tab antar-window via reparent engine | Tidak | EngineAdapter |
| TabManager | State tab (aktif/suspend/crash/destroy), urutan, pin, groups, workspace binding | Ya (suspension policy) | EngineAdapter, SessionManager |
| SessionManager | Snapshot sesi, journal exit bersih/kotor, restore bertahap (tab aktif dulu) | Ya (integritas snapshot) | StorageEngine |
| EngineAdapter | Create/show/hide/suspend/destroy WebView; navigasi; sinyal load/title/icon; konteks persisten/ephemeral; filter; data per profil | Tidak (mekanisme saja) | Wry + API engine per platform (feature-gated) |
| PrivacyEngine | Policy tracker/cookie/HTTPS-first/DoH, SitePolicy per origin, statistik blokir | **Ya** | EngineAdapter (filter/sinyal), StorageEngine |
| SecurityEngine | Keputusan permission, safe-download policy, malicious-URL policy, keystore | **Ya** | EngineAdapter, StorageEngine, OS keystore |
| StorageEngine | SQLite per-profil, migrasi berversi, backup/restore FR-17, SettingKV | Ya (integritas data) | Direktori profil |
| DownloadManager | Antrean/progres/paus-resume dari sinyal engine; peringatan tipe berisiko; lokasi dipilih lewat dialog sistem (core-mediated) | Ya (risk policy) | EngineAdapter, SecurityEngine |
| SettingsEngine | Tipe settings terversi (privasi/tampilan/search/proxy-DoH FR-14) | Parsial | StorageEngine |
| UpdateEngine | Cek versi, verifikasi signature+checksum **sebelum** pasang, rollback | **Ya** | Kanal resmi, OS |
| DeveloperTools | Observasi read-only: network/header/JSON/cert + inspector engine; masking header sensitif; tanpa persistensi body | Tidak (observasi) | EngineAdapter; lazy-loaded |
| Observability | Log `tracing` teredaksi, retensi terbatas, ekspor manual (FR-21) | Ya (redaksi) | Seluruh core |
| Frontend (React/TS) | Shell UI, intent pengguna, tampilan status; i18n + a11y | **Tidak pernah** | IPC saja |

## 3. Pemisahan konsep yang wajib tegas (menjawab konflik C-04)

- **Profile** = akar isolasi data (direktori + DB sendiri; FR-16).
- **Window** = permukaan native; satu window dapat memuat tab dari
  workspace aktif profil itu.
- **Workspace** = kumpulan tab/konteks bernama di dalam profil (FR-13);
  bukan pemisah data.
- **Tab** dimiliki satu workspace pada satu waktu; dimiliki window secara
  tampilan. Kepemilikan persisten tunggal diputuskan di spike (snapshot
  sesi menyimpan urutan workspace→tab, window bersifat derivatif saat
  restore). Data sesi privat **tidak pernah** masuk entitas persisten.

Model entitas acuan: PRD Tabel 29 (Profile, Tab, SessionSnapshot,
HistoryEntry, Bookmark/Folder, Download, PermissionGrant, SitePolicy,
SettingKV) — semua bermigrasi berversi; web storage engine di luar DB.

## 4. Kontrak IPC (PRD 10.4, dipertajam sebagai planning)

Aturan: nama `domain_aksi`; tipe Serde di Rust adalah sumber kebenaran dan
digenerate ke TypeScript; kontrak berversi; command tak dikenal ditolak +
dicatat (kriteria penerimaan 6.10).

Contoh awal (bukan daftar final — tambahan wajib allowlist + review):

| Jenis | Nama | Arah | Isi (ringkas) |
|---|---|---|---|
| Command | `tab_open/tab_close/tab_activate` | UI→Core | profileId, url, opsi restore → TabState |
| Command | `nav_go/nav_back/nav_reload` | UI→Core | tabId, URL/query |
| Command | `bookmark_add/bookmark_list` | UI→Core | url/judul/folder; daftar terpaginasi |
| Command | `privacy_site_policy_set` | UI→Core | origin, level → policy tersimpan |
| Command | `download_pause/download_resume` | UI→Core | downloadId |
| Command | `permission_respond` | UI→Core | requestToken + keputusan/ingat |
| Event | `tab_updated/load_progress` | Core→UI | tabId, status, progress, judul |
| Event | `download_progress` | Core→UI | downloadId, bytes, status |
| Event | `permission_requested` | Core→UI | origin, jenis izin, requestToken |
| Event | `filter_stats_updated` | Core→UI | agregat blokir per situs/hari |
| Event | `update_available` | Core→UI | versi, catatan rilis, status signature |

Semantik error/retry/idempotency belum ditetapkan PRD (Missing #6) —
ditetapkan di fase kontrak sebelum frontend paralel dimulai.

## 5. Lifecycle aplikasi (PRD Tabel 30)

- **Startup bersih**: muat konfigurasi → layanan privasi siap → baru buat
  WebView pertama → pulihkan sesi bertahap (aktif dulu, lain lazy) →
  scheduler latar (update filter, maintenance DB) di window idle.
- **Startup kotor**: deteksi via lock/journal → tawarkan pemulihan →
  validasi integritas DB; gagal → backup DB lalu rebuild sebelum lanjut.
- **Runtime**: suspension tab non-aktif; pekerjaan latar hanya idle window.
- **Shutdown**: simpan snapshot → flush SQLite → stop scheduler → tutup
  WebView rapi; timeout + force-quit terdokumentasi.
- **Crash tab/engine**: aplikasi tetap hidup; tab berstatus crash +
  tombol reload. Crash aplikasi penuh ditangani jalur startup kotor.

## 6. Error & crash handling

Error internal terstruktur per subsistem; yang melintasi IPC tersanitasi
(tanpa URL/path/body). Crash WebView ≠ crash aplikasi. Shutdown timeout dan
force-quit didokumentasikan di UX, bukan perilaku implisit.

## 7. Frontend architecture (konseptual)

Shell React + TypeScript (Tailwind, Radix UI, Lucide, Zustand untuk state
UI — PRD Tabel 27). Direktori fitur mengikuti modul produk
(browser/tabs/bookmarks/history/downloads/privacy/developer). Zustand
**hanya** memegang state tampilan; tidak ada keputusan policy, tidak ada
akses DB/filesystem. CSP ketat untuk UI internal (Security Core #9) dan
i18n/a11y sejak hari pertama (FR-18/19).

## 8. Subsystem notes

- **Storage**: satu SQLite per profil; migrasi berversi; ekspor FR-17
  format portabel berversi dan wajib diuji restore.
- **Settings**: skema terversi di SettingKV; perubahan breaking = migrasi.
- **Update**: kanal resmi tunggal, signature wajib, rollback selalu ada
  (detail `SECURITY_PRIVACY_PLAN.md` § update).
- **Observability**: lihat `SECURITY_PRIVACY_PLAN.md` § logging.
