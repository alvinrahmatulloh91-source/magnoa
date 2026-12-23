# Product Understanding — MAGNOA

> Baseline: `PRD_Magnoa_v1.1.docx` (versi 1.1, 23 Desember 2026, status PRD:
> *Implementation-Ready Draft*). Dokumen ini tidak mengubah visi, ruang lingkup,
> atau keputusan produk PRD. Enam keputusan besar PRD (A–F) berstatus
> **Rekomendasi Final — Menunggu Ratifikasi** sampai tertulis di decision log.
>
> Konvensi di seluruh `docs/planning/`: **Fakta PRD** = dinyatakan eksplisit di
> PRD · **Terverifikasi eksternal** = dicocokkan ke dokumentasi resmi pada
> 2026-12-23 (lihat `TECHNICAL_FEASIBILITY.md`) · **Asumsi** = belum dibuktikan ·
> **Rekomendasi** = usulan planning · **Pending validation** = wajib dibuktikan
> spike/test sebelum dikunci.

## 1. Masalah yang diselesaikan (Fakta PRD, Bab 2.1)

1. **Monokultur engine** — pasar desktop didominasi turunan Chromium; beberapa
   perusahaan mengendalikan codebase yang dipakai mayoritas pengguna.
2. **Konsumsi resource besar** — ratusan MB sampai beberapa GB RAM saat banyak
   tab; menyulitkan laptop lama/RAM terbatas (persona Bagas, Rina).
3. **Privasi bukan default** — telemetry dan konfigurasi privasi manual yang rumit.
4. **UI ramai tanpa struktur** — pengguna umum terbebani; developer tetap
   kekurangan alat yang relevan.

Ruang kosong produk: browser yang menempatkan privasi + keamanan sebagai
fondasi sejak hari pertama, efisien resource, dan menyediakan toolkit developer
terintegrasi tanpa mengganggu pengguna umum.

## 2. Posisi & diferensiasi (Fakta PRD, Bab 2.4)

POSISI: browser desktop generasi berikut — *Lightweight. Secure. Yours.*
Kalimat uji setiap keputusan (Bab 3.1): *apakah fitur menambah kendali pengguna
atas data dan resource-nya, atau menambah kendali vendor atas keduanya?*

Empat klaim yang **harus dapat dibuktikan**, bukan slogan:

| Klaim | Bukti yang diwajibkan PRD |
|---|---|
| Privacy by default | Proteksi aktif sejak instalasi; data lokal (Bab 6) |
| Efisiensi terukur | Benchmark skenario nyata S1–S7 (Bab 9), bukan startup kosong |
| Developer-ready | Toolkit terintegrasi, tidak memuat resource saat tertutup (US-06) |
| Transparansi open-source | Kode dapat diaudit publik; tanpa akun wajib; tanpa telemetry invasif |

Pelajaran kompetitor yang mengikat (Bab 2.3): kompatibilitas adalah alasan utama
orang memilih browser (Chrome); privasi dapat menjadi diferensiasi jika
konsisten (Brave); UX berani hanya bernilai bila keberlanjutan jelas (Arc).

## 3. Visi, pilar, dan dua karakter produk (Fakta PRD, Bab 3)

Dua karakter sekaligus: **general browser** untuk semua orang dan **developer
browser** saat panel dibuka. Mekanismenya modularitas + lazy loading — pengguna
umum tidak menanggung biaya resource fitur developer (Bab 3.3, 7.1).

| Pilar | Definisi operasional | Ukuran keberhasilan |
|---|---|---|
| Privacy First | Proteksi default aktif, data lokal, tanpa akun wajib, sinkronisasi opsional terenkripsi | Privacy Core P0 aktif default; KPI blocking (Bab 9) |
| Performance | Modular services, lazy init, tab suspension, storage efisien | KPI startup/RAM/CPU idle pada benchmark |
| Developer Ready | Network inspector, JSON viewer, DNS lookup, certificate viewer | Toolkit tidak berjalan/memakan RAM saat tertutup |
| Modern Experience | Dark mode default, layout bersih, privacy indicator mudah dibaca | Uji usability internal lulus |

## 4. Target pengguna (Fakta PRD, Bab 4)

Persona berasal dari pola penggunaan, **bukan survei pasar formal** (angka
segmentasi tidak dibuat-buat — Asumsi yang harus diperbarui setelah riset
pengguna internal berjalan):

| Persona | Profil | Kebutuhan penentu | Pemenang fitur |
|---|---|---|---|
| Rina — umum privacy-aware | Profesional non-teknis, laptop 8 GB | Proteksi tanpa konfigurasi, ringan, UI jelas | Privacy Center + indicator (US-01–03) |
| Dimas — software engineer | Full-stack, Linux utama | Network inspector, JSON viewer, DNS, cert viewer | Developer Toolkit (US-04–06) |
| Bagas — power user/mahasiswa | Banyak tab & konteks | Tab groups/workspace, suspension, session restore | Productivity + suspension (US-07–09) |

Urutan prioritas pengguna umum lebih dulu (Bab 4.3): fitur developer bergantung
pada core browsing + privasi yang stabil.

## 5. Tujuan produk (Fakta PRD, Bab 3.4)

1. Browser Linux-first stabil untuk harian: multi-tab, bookmark, history,
   download manager, session restore, workspace.
2. Privasi sebagai perilaku default: tracker blocking, kontrol cookie pihak
   ketiga, HTTPS-first, DoH sejak instalasi.
3. Efisiensi resource **terbukti** via benchmark + KPI, tab suspension.
4. Developer toolkit relevan tanpa membebani pengguna umum.
5. Fondasi dapat dipertahankan: core Rust modular per-crate, pengujian otomatis,
   jalur migrasi platform/engine yang jelas.
6. Open-source transparan, kebijakan privasi publik, update aman.

Catatan koreksi planning lama: butir 1 menyebut Linux-*first* (Keputusan B),
bukan Linux-*only*. Target jangka panjang tetap Linux, Windows, macOS — tetapi
klaim "supported" per platform hanya boleh setelah pengujian platform itu
sendiri (lihat `TESTING_QA_PLAN.md`).

## 6. Batasan / non-tujuan v1 (Fakta PRD, Bab 3.5) — mengikat

- Tidak membuat browser engine sendiri untuk v1 (Servo = riset terpisah).
- Tidak menargetkan mobile pada v1 (arsitektur dijaga agar porting tidak
  menulis ulang core).
- Tidak ada akun wajib, tidak ada telemetry invasif.
- AI bukan fitur utama/ketergantungan (Bab 7.6) — hanya modul opsional kelak.
- Tidak menjanjikan dukungan ekstensi Chrome penuh (WebKitGTK tidak
  menjalankannya; risiko R-02).
- Tidak mengejar paritas fitur 1:1 dengan Chrome/Brave.

## 7. Keputusan arsitektur penentu makna produk (Fakta PRD, Bab 5.1)

Rust adalah fondasi **aplikasi** (core, storage, privasi, sistem), bukan engine.
Rendering memakai engine matang. Konsekuensi jujur yang wajib melekat pada
seluruh komunikasi produk: konsumsi RAM tetap sangat dipengaruhi engine,
website, jumlah tab, dan proses rendering — klaim performa tidak pernah
berbasis bahasa pemrograman, hanya berbasis benchmark Bab 9.

Rekomendasi MVP PRD: **Rust + Tauri 2 + Wry + WebKitGTK (Linux)**,
UI React + TypeScript. Servo (`v0.9.0`, 11 Desember 2026 — terverifikasi
eksternal) tetap jalur riset; CEF dievaluasi ulang di gate Phase 3→4
berdasarkan data Compatibility Suite, bukan asumsi.

## 8. deliverable planning terkait

- Requirement teruji: `PRD_REQUIREMENTS_MATRIX.md` (FR-01–21, NFR-01–14, US-01–09).
- Kelayakan engine: `TECHNICAL_FEASIBILITY.md` (capability matrix terverifikasi).
- Keputusan A–F + keputusan terbuka: `TECHNICAL_DECISIONS.md`.
- **Asumsi persona dan semua angka target performa belum terverifikasi**
  sampai riset pengguna, spike (PRD 5.10), dan baseline Phase 4 berjalan.
