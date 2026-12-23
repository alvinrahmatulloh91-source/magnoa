# System Diagrams (Mermaid)

> Semua diagram konseptual untuk planning. Tidak ada diagram yang menyatakan
> fitur lintas-platform "sama" — perbedaan engine sengaja digambar di batas
> EngineAdapter.

## 1. Arsitektur aplikasi berlapis

```mermaid
flowchart LR
  subgraph FE["Frontend semi-terpercaya"]
    UI["React/TypeScript shell<br/>state UI saja, tanpa policy"]
  end
  subgraph CORE["Core Rust terpercaya"]
    IPC["IPC boundary<br/>allowlist + validasi tipe + versi"]
    APP["ApplicationController"]
    WM["WindowManager"]
    TM["TabManager"]
    SM["SessionManager"]
    PE["PrivacyEngine"]
    SE["SecurityEngine"]
    ST["StorageEngine"]
    DM["DownloadManager"]
    CFG["SettingsEngine"]
    UP["UpdateEngine"]
    DT["DeveloperTools<br/>lazy, read-only"]
    OBS["Observability<br/>log teredaksi"]
  end
  subgraph PLAT["Platform adapter - feature-gated"]
    EA["EngineAdapter"]
    GTK["Linux: Wry / WebKitGTK"]
    WV["Windows: Wry / WebView2"]
    WK["macOS: Wry / WKWebView"]
  end
  DB[("SQLite per profil<br/>migrasi berversi")]
  KS["OS keystore"]
  ENG["Data website engine<br/>cookie/cache per profil"]

  UI -->|"command tervalidasi"| IPC
  IPC --> APP
  APP --> WM & TM & SM & PE & SE & ST & DM & CFG & UP & DT
  IPC -->|"event tersanitasi"| UI
  WM --> EA
  TM --> EA
  PE --> EA
  SE --> EA
  DM --> EA
  DT --> EA
  SM --> ST
  CFG --> ST
  SE --> KS
  EA --> GTK & WV & WK
  ST --> DB
  EA --> ENG
  PE -->|"statistik blokir"| OBS
```

## 2. Trust boundary & aliran data (PRD Tabel 13/14)

```mermaid
flowchart TD
  WEB["Konten web - TIDAK terpercaya"] --> ENG["Platform engine"]
  ENG -->|"sinyal: navigasi, download, permission, resource"| CORE["Core Rust - TERPERCAYA<br/>semua keputusan sensitif"]
  CORE -->|"IPC allowlist, tipe tervalidasi"| IPCB["Batas IPC"]
  IPCB --> UI["Frontend React - semi-terpercaya<br/>tanpa akses DB/filesystem/policy"]
  CORE --> OS["OS - mekanisme saja<br/>keystore, sandbox, update"]
  ENG -.->|"dilarang: akses langsung ke data browser"| CORE
```

Aturan zona (PRD Tabel 13): konten web tidak pernah menerima akses langsung
ke data browser; frontend hanya lewat IPC terdaftar; core memegang semua
keputusan; OS dipakai apa adanya sebagai mekanisme, bukan arbiter privasi.

## 3. Tab lifecycle

```mermaid
stateDiagram-v2
  [*] --> Creating
  Creating --> Active: WebView siap
  Active --> Suspended: idle / tekanan memori
  Suspended --> Active: aktivasi, WebView dibuat ulang
  Active --> Crashed: crash engine/tab
  Crashed --> Active: reload oleh pengguna
  Active --> Destroyed: tutup
  Suspended --> Destroyed: tutup
  Destroyed --> [*]
```

## 4. Lifecycle aplikasi: startup → shutdown / crash

```mermaid
flowchart TD
  S["Proses mulai"] --> C{"Journal exit<br/>bersih?"}
  C -->|"ya"| CFG["Muat konfigurasi"]
  C -->|"tidak"| VAL["Validasi integritas DB<br/>gagal: backup lalu rebuild"]
  VAL --> CFG
  CFG --> PRIV["Layanan privasi siap"]
  PRIV --> WV1["WebView pertama dibuat"]
  WV1 --> REST["Restore sesi bertahap<br/>tab aktif dulu, sisanya lazy"]
  REST --> RUN["Runtime<br/>suspension + scheduler idle"]
  RUN --> SH["Shutdown bersih<br/>snapshot - flush DB - stop scheduler"]
  RUN --> CR["Crash tab"] --> RUN
  SH --> END["Selesai"]
```

## 5. Isolasi profil vs sesi privat

```mermaid
flowchart LR
  PROF["Profile persisten<br/>DB sendiri + data manager sendiri"] --> REG["Sesi reguler per profil"]
  PRIV["Jendela privat"] --> EPH["Konteks ephemeral engine<br/>in-memory, tanpa tulis disk"]
  EPH -.->|"dilarang"| DBP[("Entitas persisten<br/>history/bookmark/snapshot")]
  REG --> DBP
  PRIV -.->|"tanpa anonimitas jaringan:<br/>ISP/situs tetap melihat trafik"| NET["Jaringan"]
```

Mode privat melindungi data sesi lokal. Ia **bukan** anonimitas terhadap
ISP, operator jaringan, atau situs yang dikunjungi (PRD 6.9).

## 6. Permission flow (default-deny)

```mermaid
sequenceDiagram
  participant Web as Konten web
  participant Eng as Engine
  participant Core as Core Rust - SecurityEngine
  participant UI as Frontend
  Web->>Eng: minta kamera/mikrofon/lokasi
  Eng->>Core: sinyal permission-request
  Core->>Core: cek PermissionGrant tersimpan per origin
  alt Sudah ada keputusan tersimpan
    Core-->>Eng: allow/deny sesuai grant
  else Belum ada
    Core-->>UI: event permission_requested + requestToken
    UI-->>Core: keputusan pengguna (+ingat?)
    Core->>Core: simpan/tolak grant di SQLite
    Core-->>Eng: allow/deny
  end
```

## 7. Update & rollback

```mermaid
flowchart LR
  CH["Kanal resmi tunggal"] --> DL["Unduh artefak + checksum + signature"]
  DL --> VER{"Verifikasi signature<br/>dan checksum valid?"}
  VER -->|"tidak"| REJ["Tolak update<br/>versi aktif tidak berubah"]
  VER -->|"ya"| INS["Pasang"]
  INS --> SMK["Smoke test"]
  SMK -->|"gagal"| RB["Rollback ke versi sebelumnya<br/>juga bertanda tangan"]
  SMK -->|"lulus"| OK["Versi baru aktif"]
```

## 8. Download flow (ringkas)

```mermaid
flowchart LR
  SIG["Sinyal download dari engine"] --> DM["DownloadManager<br/>antrean + progres"]
  DM --> RISK{"Tipe berisiko?"}
  RISK -->|"ya"| WARN["Peringatan eksplisit<br/>tidak auto-run"]
  RISK -->|"tidak / lanjut"| SAVE["Simpan via alur yang<br/>diizinkan pengguna"]
  DM --> PAUSE["Pause / resume / batal"]
```

Detail kontrol keamanan update/download ada di `SECURITY_PRIVACY_PLAN.md`.
