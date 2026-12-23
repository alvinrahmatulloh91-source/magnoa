# Performance Benchmark Plan

> Baseline: PRD Bab 9. Prinsip (9.1): ukur **penggunaan nyata** (tab aktif,
> latar, media, durasi panjang) — bukan startup kosong. Kebijakan target
> (9.5): **baseline dulu, target kemudian**; angka KPI adalah target awal
> yang divalidasi Phase 4, tidak dijanjikan ke publik sebelum pengujian
> selesai. Hasil selalu berpasangan: platform + versi engine + versi build.

## 1. Test environment & pembekuan

Usulan PRD 9.5 (belum dibekukan — keputusan D-03): laptop kelas menengah
4 core/8 thread, RAM 8 GB, SSD NVMe, iGPU, 1080p; OS utama EndeavourOS
(Arch, kernel terkini) + satu distro stabil pembanding (mis. Fedora
Workstation); jaringan terkontrol.

Setiap run mencatat: CPU/governor & mode daya, RAM, kernel, distro,
Tauri/Wry/WebKitGTK/GTK exact versions, GPU/driver, kondisi jaringan,
skala display. Kondisi **dibekukan sebelum Phase 4** dan tercantum di
setiap laporan; perubahan kondisi = baseline baru, bukan perbandingan.

Untuk Linux multi-proses (app + engine/Network/Web processes — pemisahan
proses bergantung build WebKitGTK), metrik memori dilaporkan dua lapis:

- **RSS total** seluruh proses aplikasi+engine (definisi operasional PRD), dan
- **PSS** (`smtplib`/`/proc/*/smaps_rollup` setara) untuk membagi halaman
  bersama secara proporsional — RSS saja menggelembungkan/multi-hit
  halaman bersama antar-proses. Alat ukur spesifik dipilih dan diverifikasi
  di spike (belum diputuskan; tidak diinstal pada tahap planning).

## 2. Skenario wajib (PRD 9.3)

| ID | Skenario | Yang diukur |
|---|---|---|
| S1 | Aplikasi baru dibuka | Startup dingin/warm, RAM awal settle |
| S2 | 5 tab aktif | RAM, CPU, latensi navigasi |
| S3 | 10 tab sebagian non-aktif | Efektivitas tab suspension |
| S4 | 20 tab | Memory-aware management saat tekanan |
| S5 | Video + website berat | Stabilitas + resource beban tinggi |
| S6 | Idle 5 menit tanpa aktivitas | CPU idle rata-rata |
| S7 | Pengulangan startup/RAM | Median + variabilitas (bukan best run) |

Profil situs antar-skenario memakai daftar tetap (subset Compatibility
Suite, bukan situs acak); skenario media (S5) dipisah dari kompatibilitas
codec/DRM agar kegagalan media tidak mencemari metrik CPU/RAM.

## 3. Definisi operasional metrik (PRD Tabel 26)

| Metrik | Definisi pengukuran |
|---|---|
| Startup time | Eksekusi proses → frame UI pertama siap input (marker di kode); cold start |
| Idle RAM | Total RSS (+PSS) seluruh proses setelah settle 60 detik, 1 tab kosong |
| Tab RAM | Total RSS/PSS skenario S2/S4 setelah suspension bekerja; juga rata-rata per tab |
| CPU idle | Rata-rata % CPU selama 5 menit tanpa aktivitas (S6). **Basis % wajib didefinisikan saat freeze** (persen 1 core vs total kapasitas — PRD belum menetapkan; Missing operasional D-03) |
| Navigation latency | Mulai navigasi → event load selesai; median 20 navigasi ke situs uji sama |
| Memory recovery | Penurunan RSS setelah 10 tab ditangguhkan, % dari RSS sebelum suspension |
| Database performance | Latency operasi SQLite kunci (buka profil, tulis snapshot sesi, cari history) — definisi alatnya dibekukan di Phase 2→4 |
| Responsiveness | Waktu input→frame pada aksi UI inti (buka tab, pindah tab, ketik address bar); definisi alat dibekukan Phase 4 |
| Package size | Ukuran paket instalasi bersih per format, tanpa dependensi runtime sistem |

## 4. Teknik optimalisasi yang dibenarkan untuk diukur (PRD Tabel 24)

Lazy initialization · tab suspension · memory-aware tab management ·
SQLite efisien · async via Tokio (bukan di UI) · background scheduler di
window idle · resource caching aman · modular services. Setiap teknik
diuji lewat delta skenario yang relevan (mis. suspension lewat S3→S4
memory recovery), bukan diklaim dari desain.

## 5. Target & ambang penerimaan (status jujur)

| KPI | Target awal PRD | Status |
|---|---|---|
| Startup dingin S1 | ≤ 3 detik, median 10× | Target awal (NFR-01) — direvisi data |
| RAM idle 1 tab S1 | ≤ 300 MB (RSS, settle 60 dtk) | Target awal |
| RAM 20 tab S4 | Di bawah ambang internal disetujui | **Belum ada angka** (NFR-02, D-03) |
| CPU idle S6 | ≤ 2% rata-rata 5 menit | Target awal (NFR-03) |
| Cakupan tracker blocking | ≥ 90% sampel daftar uji (sub EasyPrivacy) | Fase P3 |
| Crash rate | < 1% sesi beta internal | P5–P6 |
| Regression guard | Tak ada regresi >10% antar rilis | CI mingguan, P4+ |
| Ukuran paket | Dokumentasikan tren; target di Phase 4 | Belum ada angka |

Metodologi: ≥10 run per skenario, **median** dilaporkan + sebaran
(min–maks/kuartil) — "angka terbaik" dilarang. Revisi target hanya via
keputusan terdokumentasi; laporan lama tidak diubah diam-diam.

## 6. Alur gate

Spike mengukur versi kasar S1/S2/S6 sebagai baseline pertama (PRD 5.10) →
Phase 4 mengukur S1–S7 penuh + membekukan metodologi hardware/alat →
target mengikat MVP dan rilis ditetapkan dari baseline → regression guard
CI sejak itu. Tanpa baseline, tidak ada klaim performa publik (R-04).

## 7. Baseline terukur pertama (2026-12-23, v0.1.0)

Release binary, Broadway backend, halaman uji lokal, EndeavourOS host di
atas. Script: `tests/benchmark/`.

- Startup→page-finished (5 run, log delta): median **0.385 s**.
- Memori shell+1 tab: **RSS ≈912 MB**, **PSS ≈309 MB** (shared libs
  terhitung per proses pada RSS: 2 WebProcess + 2 NetworkProcess).
- Kesimpulan: target KPI "RSS ≤300 MB" (§5) **tidak dapat dicapai secara
  definisi** pada arsitektur multi-proses WebKitGTK; rekomendasi ubah
  definisi ke PSS (D-03/D-04). S2–S7 penuh, settle 60 dtk, dan cold-start
  desktop jaringan-nyata masih pending (sesi terkunci saat pengukuran).
