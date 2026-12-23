# Security & Privacy Plan — Threat Model & Kontrol

> Baseline: PRD Bab 6 (6.1 prinsip, 6.5 data protection, 6.8 threat model,
> 6.9 spesifikasi teknis, 6.10 acceptance + disclosure) dan Bab 10.7/10.8,
> 12.3. Aturan dokumen ini: **tidak ada klaim keamanan yang belum dapat
> dibuktikan** — setiap klaim di bawah bertanda sumbernya.

## 1. Aset & adversary (PRD 6.8)

Aset: data browsing (history/cookie/cache), kredensial & token, integritas
aplikasi + update, kendali perangkat (kamera/mikrofon/lokasi).

| Ancaman | Vektor | Kontrol utama (PRD Tabel 14) |
|---|---|---|
| Website berbahaya | Eksploitasi engine, skrip jahat | Sandbox/site isolation sebatas engine*, tanpa FS bagi situs, CSP UI |
| Pelacakan lintas-situs | Tracker, cookie 3P, fingerprinting | Blocking default, kontrol cookie, reduksi sinyal, statistik transparan |
| Izin tak sah | Minta kamera/mik/lokasi/notif | Default-deny, prompt per-origin, revoke |
| File berbahaya | Unduhan malware/tipe berisiko | Safe download, peringatan, tanpa auto-run |
| Manipulasi update | MITM, paket palsu, server kompromi | Signature+checksum+rollback, kanal tunggal |
| Kompromi UI internal | Injeksi web→frontend/IPC berbahaya | IPC allowlist tervalidasi, CSP ketat |
| Eksfiltrasi data lokal | Frontend/dependensi jahat membaca data | Frontend tanpa akses data; cargo-deny; SBOM |
| Kebocoran via log | Diagnostik menulis konten browsing | Log tanpa konten; retensi terbatas; ekspor manual |

\*Lihat §4: site isolation/sandbox adalah klaim yang **tidak boleh**
dinyatakan penuh sampai terverifikasi di engine/platform target.

## 2. Trust boundaries (PRD Tabel 13 — persis)

| Zona | Kepercayaan | Aturan komunikasi |
|---|---|---|
| Konten web (engine) | Tidak terpercaya | Tak pernah akses langsung ke data browser; keluar hanya via sinyal engine yang diputuskan core |
| Frontend UI (React) | Semi-terpercaya | Hanya IPC allowlist tervalidasi (10.4); tanpa DB/FS/policy |
| Core Rust | Terpercaya | Pemegang semua keputusan sensitif; `unsafe` terdokumentasi saja; diaudit rutin |
| OS/platform | Terpercaya sebatas mekanisme | Keystore/sandbox/update OS dipakai apa adanya; bukan penentu policy privasi produk |

Aliran data: web → engine → sinyal → core → IPC tervalidasi → UI.
(SYSTEM_DIAGRAMS §2, §5, §6.)

## 3. Engine vs Magnoa — siapa menjamin apa

| Engine/platform *dapat* menyediakan (setelah diverifikasi spike) | Magnoa *wajib* implementasikan sendiri |
|---|---|
| Perilaku TLS/validasi sertifikat engine | Semua keputusan policy (blokir/izin/download/update) |
| Sinyal navigasi/download/permission/resource | IPC allowlist + validasi tipe + CSP |
| DataManager ephemeral & per-profil | Pemetaan profil→konteks; larangan snapshot privat ke disk |
| Content-filter store (WebKit) / profil InPrivate (WebView2) / non-persistent store (WKWebView) | Pipeline filter, konversi daftar, pembaruan terjadwal ber-checksum |
| Inspector DevTools engine | Masking header sensitif, larangan persistensi body, lazy-load toolkit |
| Keystore OS (Secret Service di Linux) | Menonaktifkan penyimpanan kredensial bila keystore absen (tanpa fallback plaintext) |
| Mekanisme update OS/format paket | Verifikasi signature sebelum pasang + rollback |

## 4. Spesifikasi teknis proteksi (PRD Tabel 15)

| Fitur | Keputusan mengikat | Status/bukti |
|---|---|---|
| Tracker blocking | Format mengikuti `WebKitUserContentFilter` (JSON rule set Safari); dasar EasyPrivacy + daftar internal; update terjadwal harian ber-checksum+versi; exception per-situs di Privacy Center | Konverter daftar = Missing #4; KPI ≥90% sampel (P3) |
| DoH | Provider dipilih pengguna (usulan default Quad9; alt Cloudflare/NextDNS kustom); fallback ke DNS sistem hanya bila DoH gagal + indikator UI; query DNS tak ke log disk | Default final = D-05 |
| Fingerprinting | **P2 provisional, jujur soal batas**: butuh dukungan engine; evaluasi reduksi API via script filter; tanpa klaim anti-fingerprinting penuh | Konflik C-01 |
| HTTPS-first | Upgrade otomatis http→https; fallback HTTP hanya host gagal-upgrade kunjungan itu + indikator "Not Secure" jelas; HSTS dihormati | — |
| Private browsing | Konteks ephemeral in-memory; cache/cookie/history privat tak pernah ke disk (diuji forensik); identitas visual tegas. **Bukan anonimitas** dari ISP/operator/situs | Uji forensik 6.10 |
| Secure storage | Keystore OS (Secret Service API Linux); keystore absen → fitur kredensial **dimatikan**, bukan plaintext | Perilaku UI = Missing #11 |
| Malicious URL | Kandidat daftar publik (URLhaus/OpenPhish) + opsi lookup lokal berbasis hash agar URL tak dikirim; update harian; sumber final ditetapkan Phase 3 di kebijakan privasi | D-05 |
| Updates | Kanal tunggal; paket ditandatangani (minisign/GPG) + checksum; verifikasi wajib sebelum pasang; gagal = ditolak, versi aktif utuh; rollback selalu tersedia | Key custody = Missing #10 |
| Permissions | Default-deny semua kategori; prompt eksplisit per-origin + "ingat keputusan"; tersimpan SQLite; revocable di Privacy Center | — |

Prinsip data pengguna (PRD 6.5): data lokal default · tak ada kirim history
ke server developer · telemetry hanya opt-in non-browsing · tanpa akun
wajib · sync opsional E2E · hapus kapan saja (one-click per rentang).

## 5. Kontrol tambahan lintas-bab

- **Dependensi & lisensi**: audit rutin `cargo-audit`/`cargo-deny` tanpa
  critical per PR (NFR-04); daftar lisensi izinkan di TECHNICAL_DECISIONS;
  THIRD-PARTY-NOTICES + SBOM CycloneDX tiap rilis (PRD 10.7).
- **Logging/observability** (PRD 10.8): `tracing` berlevel; larangan menulis
  URL penuh/body/judul ke log default (pakai ID korelasi); retensi lokal
  terbatas (usulan 7 hari — ratifikasi D-09); crash report opt-in tanpa URL
  secara default; ekspor log hanya manual dari settings.
- **Distribusi** (PRD 12.3): GitHub Releases kanal tunggal; SHA-256 +
  minisign/GPG; versi WebKitGTK dibundel/dibutuhkan dicantumkan per rilis;
  patch keamanan ≤14 hari dari advisory upstream (NFR-14).
- **Batasan Rust** (PRD 6.4): keamanan core ≠ keamanan browser. Engine C++,
  dependensi, sandbox, FFI CEF (bila dipilih), dan update tetap diaudit;
  audit eksternal sebelum rilis 1.0 publik.

## 6. Security acceptance criteria (PRD 6.10 — diuji tiap rilis)

1. Tanpa `unsafe` tak terdokumentasi; cargo-audit/deny lulus tanpa critical.
2. Seluruh IPC di allowlist + tervalidasi tipe; asing ditolak & dicatat.
3. CSP frontend ketat: konten web tak dapat panggil API internal di luar kontrak.
4. Semua permission default-deny pada instalasi bersih.
5. Update tanpa signature valid ditolak; rollback teruji.
6. Sesi privat tanpa jejak di disk — **uji forensik** scan media penyimpanan.
7. Log bebas konten browsing — diuji pada sampel skenario S1–S7.

## 7. Vulnerability disclosure (PRD 6.10)

Sebelum rilis publik: `SECURITY.md` + `security.txt` — kontak khusus,
triase & respons awal ≤3 hari kerja, perbaikan critical ≤14 hari,
pengungkapan terkoordinasi setelah patch, kredit pelapor opsional.

## 8. Security testing (ringkas → TESTING_QA_PLAN)

Fuzz/tipe IPC · bypass CSP · default+revoke permission · forensik privat ·
update signed/invalid/corrupt · perilaku unduhan jahat · scan log
(URL/body/header) · respons CVE/advisory · audit eksternal pra-1.0.
