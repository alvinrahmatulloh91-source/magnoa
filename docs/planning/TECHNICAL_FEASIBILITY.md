# Technical Feasibility — Engine & Rust Architecture

> Metode: capability matrix memisahkan (a) kemampuan **engine native**,
> (b) yang **diekspos Wry/Tauri**, (c) yang harus dibangun Magnoa. Status
> memakai enum persis: `Supported` · `Partially Supported` ·
> `Unsupported` · `Requires Custom Implementation` ·
> `Not Yet Verified`.
>
> **Tanggal verifikasi eksternal: 2026-12-23** (sumber resmi di §6).
> "Supported" di tabel berarti API terdokumentasi resmi — bukan berarti
> sudah teruji di Magnoa. Semua baris tetap wajib dijawab ulang pada
> technical spike PRD 5.10 sebelum estimasi dikunci.

## 1. Rekomendasi yang dipertahankan (Fakta PRD + terverifikasi)

MVP Linux: **Tauri 2 + Wry + WebKitGTK**, core Rust + UI React/TypeScript.
Alasan (PRD 5.3, 5.6 — matriks berbobot kualitatif 3,90 vs CEF 3,75 vs
Servo 2,50): kecepatan MVP tim kecil, resource relatif ringan, jalur eskalasi
CEF terukur. Servo = program riset terpisah; CEF = gate kompatibilitas.

Koreksi penting hasil verifikasi 2026-12-23 terhadap draft lama **dan**
terhadap bunyi PRD Tabel 9 (keduanya terlalu pesimistis di sebagian titik):

1. **Multi-WebView ada, tetapi unstable.** Tauri 2 menyediakan
   `Window::add_child` (multiwebview) hanya dengan crate feature
   `unstable`, desktop-only; JS API child webviews juga unstable. Wry mentah
   mendukung banyak `WebView` per window (`build_as_child`/`build_gtk` +
   bounds manual saat resize). → Strategi TabManager tetap custom, dan
   keputusan menerima feature unstable adalah **keputusan yang butuh
   persetujuan** (D-07 di TECHNICAL_DECISIONS). Perilaku lifecycle +
   biaya per WebView tetap Not Yet Verified sampai spike.
2. **Wry mengekspos handler terbatas yang nyata**: navigation handler
   (allow/deny URL), download started/completed handler, dan devtools
   (`open_devtools` — hanya debug builds atau feature `devtools`). Ini
   **bukan** API intercept request generik, bukan manajemen cookie/filter/
   permission generik. PRD Tabel 9 benar pada substansi itu.
3. **DevTools Wry di macOS**: feature `devtools` untuk release memakai
   private API dan tidak disarankan untuk App Store (docs.rs wry).
   Di Windows, `close_devtools` tidak didukung. → per-platform wajib spike.
4. **WebKitGTK berganti generasi API**: panduan migrasi ke WebKitGTK 6.0
   menghapus `WebContext::download-started` (diganti
   `NetworkSession::download-started`) dan memindahkan favicon database.
   → Spike wajib mengunci generasi API (GTK3/WebKit2GTK-4.x vs
   GTK4/WebKitGTK-6.0) sebelum kode platform ditulis (D-08).

## 2. Evaluasi Rust architecture (konseptual, tanpa kode)

| Aspek | Rekomendasi planning | Alasan teknis | Risiko yang diuji spike |
|---|---|---|---|
| Workspace/crate | Workspace Cargo; crate domain murni terpisah dari wiring platform (PROJECT_STRUCTURE) | Dapat diuji tanpa GUI; batas kepercayaan eksplisit | Crate terlalu dini = overengineering — buat saat butuh owner/batas nyata |
| Async runtime | Tokio untuk IO/scheduler; **main thread tetap milik GTK/event loop engine** | GTK/WebKitGTK menuntut main thread; async tidak boleh memblok UI | Bridging blocking↔async di TabManager; deadlock saat create/destroy WebView |
| Error handling | Error terstruktur per subsistem; di batas IPC hanya error tersanitasi yang keluar | Log/IPC tidak boleh membocorkan URL/body/path (PRD 10.8, 6.10) | Kebocoran via `Display`/debug format |
| IPC | Command/event allowlist tervalidasi tipe, berversi (PRD 10.4) | Satu-satunya jalur frontend↔core; permukaan serangan utama | Tool generate tipe Rust→TS belum dipilih (D-13) |
| Konfigurasi | SettingKV berversi + migrasi skema (PRD Tabel 29) | Settings per-profil (FR-14/16) | Konflik race saat dua window menulis |
| Logging | `tracing`, redaksi URL/body/header sensitif, retensi terbatas | NFR-13, FR-21 | Default handler Wry/browser mengizinkan semua download — policy harus eksplisit |
| Database | SQLite per profil + SQLx, migrasi berversi (PRD 10.1/10.5) | Data lokal efisien; DB aplikasi ≠ web storage engine | Mode SQLx (compile-time vs runtime) belum diputuskan — D-13 |
| Build | Reprodusibel di CI Linux sejak Phase 1 (PRD 12.3) | Pembaruan engine upstream mengubah perilaku | Versi WebKitGTK sistem vs runtime Flatpak berbeda |

Catatan kejujuran (PRD 5.1/6.4): Rust menekan kelas bug memory-safety di
**core**, tetapi engine (C++), dependensi, FFI, dan sandbox tetap permukaan
serangan. Klaim keamanan dibatasi pada yang teruji.

## 3. Capability matrix

Keterangan kolom: **Linux** = Wry/WebKitGTK lewat Tauri · **Windows** =
Wry/WebView2 · **macOS** = Wry/WKWebView. Baris "engine native" yang berbeda
dari eksposur Wry dicatat eksplisit.

| Kapabilitas | Linux | Windows | macOS | Catatan bukti |
|---|---|---|---|---|
| Window native + 1 WebView | Supported | Supported | Supported | Fondasi Tauri/Wry |
| Multi-WebView per window (tab) | Partially Supported | Partially Supported | Partially Supported | Tauri: feature `unstable`; Wry: multi-instance+bounds manual. Lifecycle/refresh saat resize = Not Yet Verified (spike #2) |
| Biaya resource per WebView/tab | Not Yet Verified | Not Yet Verified | Not Yet Verified | Spike ukur RSS/PSS per WebView (PRD 5.10 langkah 2) |
| Cookie & website storage per profil | Requires Custom Implementation | Requires Custom Implementation | Requires Custom Implementation | Engine: WebKitGTK `WebsiteDataManager`+`CookieManager`; WebView2 profile folder+`CookieManager`; WKWebView persistent store per-identifier (macOS 14+). Wry/Tauri tidak mengekspos generik → lapisan platform |
| Konteks privat/ephemeral | Supported (engine) / Requires Custom Implementation (integrasi) | Supported (engine: InPrivate profile) / Requires Custom Implementation | Supported (engine: `nonPersistent()`) / Requires Custom Implementation | Eksposur Wry per platform untuk ephemeral = Not Yet Verified; uji forensik tetap wajib |
| Content filter / tracker blocking | Requires Custom Implementation | Requires Custom Implementation | Platform-specific | WebKitGTK: `UserContentFilterManager` (JSON rule set Safari, sejak 2.24) — butuh konverter dari daftar EasyPrivacy-style. WebView2/WK: mekanisme setara berbeda → adapter per platform |
| Pencegatan/interaksi request jaringan | Partially Supported | Partially Supported | Partially Supported | Wry: navigation allow/deny saja. Observasi request/response penuh (network inspector) terbatas sinyal engine → cakupan jujur per PRD 7.4 |
| Keputusan navigasi (HTTPS-first dsb.) | Supported (sinyal) / Requires Custom Implementation (policy) | Partially Supported | Partially Supported | Policy di core Rust (PRD 10.2) |
| Download: sinyal mulai/selesai | Supported | Supported | Partially Supported | WebKitGTK `download-started`; Wry `with_download_started/completed_handler`. macOS: path hasil selalu kosong (limitasi API, docs.rs) |
| Download: antrean/progres/paus-resume | Requires Custom Implementation | Requires Custom Implementation | Requires Custom Implementation | DownloadManager Rust di atas sinyal engine (PRD Tabel 9) |
| Permission request (kamera/mik/lokasi/notif) | Supported (sinyal) / Requires Custom Implementation (policy+UI) | Not Yet Verified (eksposur Wry) | Not Yet Verified (eksposur Wry) | WebKitGTK `WebView::permission-request` + allow/deny; default deny bila tak ditangani |
| DevTools/inspector | Partially Supported | Partially Supported | Partially Supported | WebKitGTK `WebInspector`; Wry `open_devtools` bersyarat feature/debug; macOS release = private API. Network inspector buatan Magnoa tetap dibatasi PRD Tabel 19 |
| Info sertifikat TLS aktif | Partially Supported | Not Yet Verified | Not Yet Verified | Bergantung paparan engine/Wry; spike verifikasi per platform |
| Sandbox / site isolation | Not Yet Verified | Not Yet Verified | Not Yet Verified | Sepenuhnya bergantung proses engine + platform (mis. Flatpak sandbox ≠ engine sandbox). PRD 6.3: sebatas kemampuan engine — tanpa klaim |
| Ekstensi Chrome/WebExtension | Unsupported | Unsupported | Unsupported | WebKitGTK tidak menjalankan API ekstensi Chromium (PRD 7.8). Komunikasi produk dilarang menyiratkannya |
| Kompatibilitas website | Not Yet Verified | Not Yet Verified | Not Yet Verified | Hanya Compatibility Suite v0 (20 situs) yang boleh menjawab; klaim universal dilarang (PRD 5.9) |

Fallback mengikat (PRD 5.8): kemampuan yang tidak tersedia di platform
dinyatakan tidak tersedia di UI/dokumentasi platform itu — **tidak
di-emulasi setengah jadi** dan tidak diakali frontend.

## 4. Kandidat engine lain (posisi planning)

| Opsi | Fakta terverifikasi 2026-12-23 | Posisi |
|---|---|---|
| CEF via `cef-rs` (tauri-apps) | Binding Rust CEF aktif: rilis 158.x (Des 2026), repo diorganisasi Tauri | Gate Phase 3→4 aktif bila ≥15% situs inti gagal material tak-termitigasi (ambang diratifikasi). Biaya tetap: biner besar, multi-process lifecycle, audit C++ |
| Servo | `v0.9.0` rilis 11 Des 2026, 585 commit; Google Docs termuat hanya dengan experimental web platform features (laporan sekunder) | Riset terpisah dengan kriteria sendiri; **bukan** engine publik v1 (R-10) |
| WebView2 native (non-Wry) / WKWebView native | API profil/ephemeral kaya (lihat §3) | Hanya relevan bila porting membuktikan Wry tidak cukup — keputusan terpisah per platform |

## 5. Pertanyaan wajib yang dijawab spike (PRD 5.10)

1. Multi-WebView `unstable` di EndeavourOS: buat/tutup/pindah/suspend +
   biaya RSS/PSS per WebView; perilaku saat window resize & drag antar window.
2. DataManager persisten vs ephemeral per profil; tidak ada tulisan disk
   sesi privat (uji awal forensik).
3. Sinyal engine: content filter termuat, download-started, permission-request.
4. Compatibility Suite v0: 20 situs, 4 status, versi engine dicatat.
5. Baseline kasar S1/S2/S6 dengan hardware referensi usulan PRD 9.5.
6. Build Linux reproduksibel CI + perilaku saat WebKitGTK sistem berubah.
7. Generasi API WebKitGTK yang dikunci (GTK3/4.x vs GTK4/6.0) dan dampaknya
   pada sinyal download/network-session.

## 6. Sumber resmi terverifikasi (2026-12-23)

| Topik | Sumber |
|---|---|
| Tauri multiwebview (`add_child`, feature `unstable`) | https://docs.rs/tauri/latest/tauri/window/struct.Window.html · https://v2.tauri.app/reference/javascript/api/namespacewebview |
| Wry builder/handlers/devtools | https://docs.rs/wry/latest/wry/struct.WebViewBuilder.html · https://docs.rs/wry/latest/wry/struct.WebView.html |
| WebKitGTK data manager ephemeral | https://webkitgtk.org/reference/webkitgtk/stable/class.WebsiteDataManager.html |
| WebKitGTK content filter | https://webkitgtk.org/reference/webkit2gtk/stable/class.UserContentFilterStore.html |
| WebKitGTK permission/download/inspector | https://webkitgtk.org/reference/webkitgtk/stable/signal.WebView.permission-request.html · https://webkitgtk.org/reference/webkit2gtk/stable/signal.WebContext.download-started.html · https://webkitgtk.org/reference/webkit2gtk/stable/class.WebInspector.html |
| Migrasi WebKitGTK 6.0 | https://github.com/WebKit/WebKit/blob/main/Source/WebKit/gtk/migrating-to-webkitgtk-6.0.md |
| WebView2 profile & InPrivate | https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/multi-profile-support |
| WKWebView non-persistent store | https://developer.apple.com/documentation/webkit/wkwebsitedatastore/nonpersistent() |
| Servo 0.9.0 | https://servo.org/blog/2026/12/11/servo-0.9.0-release/ · https://github.com/servo/servo/releases/tag/v0.9.0 |
| cef-rs | https://github.com/tauri-apps/cef-rs/releases |

Baris yang tidak ada tautan API setara di atas berstatus **Not Yet Verified**
sampai spike membuktikannya — ketiadaan bukti tidak boleh ditulis sebagai
"didukung".
