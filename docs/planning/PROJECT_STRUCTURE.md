# Project Structure Planning — Monorepo Konseptual

> Baseline: PRD 10.3. Struktur ini **target arsitektur**, bukan izin membuat
> folder hari ini: folder dibuat saat modulnya mulai dibangun (PRD 10.3) dan
> hanya setelah persetujuan implementasi. Dokumen ini TIDAK menginisialisasi
> proyek.

## 1. Keputusan struktur (koreksi atas draft lama)

Draft planning sebelumnya mengusulkan 9 crate (`app-core`, `engine-adapter`,
`download-manager`, `update-engine` tambahan). Itu berisiko overengineering
untuk tim kecil dan menyimpang dari PRD 10.3 tanpa bukti. Koreksi planning:

- **Baseline = 5 crate PRD**: `browser-core`, `privacy-engine`,
  `security-engine`, `storage-engine`, `developer-tools`.
- Wiring Tauri, platform adapter, DownloadManager-as-module, dan
  UpdateEngine-as-module tinggal di `apps/desktop/src-tauri/` pada v1.
- Crate dipromosikan hanya bila ada bukti batas nyata: kebutuhan owner
  terpisah, pengujian tanpa GUI yang tidak mungkin sebagai modul, atau
  reuse lintas-aplikasi. Promosi dicatat di decision log.

## 2. Bentuk repository target

```text
/
├── apps/
│   └── desktop/
│       ├── src/                  # Frontend React + TypeScript
│       │   ├── components/       # Komponen UI bersama (Radix-based)
│       │   ├── features/
│       │   │   ├── browser/      # Address bar, navigasi
│       │   │   ├── tabs/         # Tab bar/sidebar, groups, split
│       │   │   ├── bookmarks/
│       │   │   ├── history/
│       │   │   ├── downloads/
│       │   │   ├── privacy/      # Privacy Center + indicator
│       │   │   └── developer/    # Panel toolkit lazy
│       │   ├── layouts/          # Shell, modes (focused/developer)
│       │   ├── stores/           # Zustand: state UI saja
│       │   └── styles/           # Tailwind + design tokens
│       └── src-tauri/            # Host Tauri: composition + platform
│           ├── src/
│           │   ├── browser/      # Window/Tab/Session wiring
│           │   ├── security/     # Wiring SecurityEngine
│           │   ├── privacy/      # Wiring PrivacyEngine + filter
│           │   ├── storage/      # Wiring StorageEngine
│           │   ├── networking/   # DoH/proxy wiring
│           │   └── commands/     # IPC allowlist (satu-satunya pintu UI)
│           └── Cargo.toml
├── crates/
│   ├── browser-core/       # domain tab/window/session/workspace (murni)
│   ├── privacy-engine/     # policy + filter pipeline (murni)
│   ├── security-engine/    # permission/download/URL policy (murni)
│   ├── storage-engine/     # SQLite, migrasi, backup (migrations/ di sini)
│   └── developer-tools/    # observasi read-only + masking (murni)
├── tests/                  # integration lintas-crate, compatibility, benchmark manifests
├── docs/
│   ├── planning/           # Dokumen planning ini
│   └── (kebijakan publik menyusul: PRIVACY, SECURITY - sebelum rilis publik)
├── assets/                 # Ikon/brand (nama+logo terpisah dari lisensi kode)
└── README.md
```

## 3. Tanggung jawab per crate/batas

| Area | Tujuan | Bergantung pada | Batasan akses | Hubungan |
|---|---|---|---|---|
| `browser-core` | Model domain tab/window/workspace/session + aturan suspension | Trait ke storage (abstrak) | Tanpa API platform/GUI | Dipakai wiring src-tauri |
| `privacy-engine` | Policy blocking/cookie/HTTPS/DoH/per-situs + statistik | Signal abstrak engine, storage trait | Tanpa akses DB langsung dari UI; tanpa keputusan di frontend | Di-wire ke content filter platform |
| `security-engine` | Permission/URL/download risk policy | Storage trait, keystore trait | Keputusan hanya di sini | Signal permission/download dari engine |
| `storage-engine` | SQLite per-profil, migrasi berversi, FR-17 backup | Filesystem profil | **Tidak** mencampur web storage engine (PRD 10.5) | Dipakai semua crate domain via trait |
| `developer-tools` | Network/header/JSON/cert read-only, masking | Observasi engine via trait | Tanpa persistensi body; tanpa ubah trafik | Panel lazy frontend |
| `src-tauri` (host) | Komposisi Tauri, EngineAdapter per platform (feature-gated), commands allowlist, DownloadManager/UpdateEngine sebagai modul | 5 crate + Wry/Tauri | Satu-satunya pemegang API platform; `unsafe` FFI wajib terdokumentasi | Domain tidak tahu platform |
| Frontend `src/` | Shell + panel + i18n/a11y | IPC saja | Tanpa SQL/path/policy (PRD 10.4) | Mengirim intent, menerima event |

Konfigurasi: file contoh di repo; nilai nyata pengguna di direktori profil
(lokal), bukan di repo. Migrasi DB hidup bersama `storage-engine` dan
berversi per skema SettingKV (PRD Tabel 29).

## 4. Tests, docs, CI/CD (target, belum dibuat)

- `tests/`: integration lintas-crate; manifest Compatibility Suite v0;
  skenario benchmark S1–S7 sebagai artefak terverifikasi versi.
- CI per PR: format + lint, unit/integration, `cargo audit`/`cargo deny`
  (NFR-04), cek lisensi/SBOM-notices pada rilis, build Linux reproduksibel.
- CI terjadwal: compatibility + benchmark guard (regresi >10% = gagal gate,
  KPI Tabel 25) pada environment yang dibekukan.
- Matriks platform CI menyusul **setelah** porting disetujui — tidak lebih
  awal: hijau di Linux bukan bukti Windows/macOS (NFR-08, R-01).
- Packaging smoke (Flatpak/AppImage/Arch) sejak packaging spike Phase 4.

## 5. Anti-overengineering

Jangan lahirkan crate/folder kosong "untuk masa depan". Urutan lahirnya
struktur mengikuti fase roadmap: shell+host (Phase 1) → storage/sesi
(Phase 2) → privacy/security (Phase 3) → developer-tools (Phase 5).
Servo/CEF riset hidup di branch/prototipe terpisah, bukan di tree utama v1.
