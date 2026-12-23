# Risk Register

> **ID R-01…R-11 persis PRD Tabel 34** (koreksi atas draft planning lama
> yang menggeser arti ID — traceability ke PRD harus sama). Risiko baru
> hasil audit planning memakai R-12+. Probabilitas/dampak: PRD memakai
> Tinggi/Menengah/Rendah. Review wajib di setiap phase gate + spike report;
> owner = peran (nama PIC ditetapkan saat ratifikasi).

## Register (PRD R-01…R-11)

| ID | Risiko | P | I | Mitigasi (PRD) | Trigger/owner |
|---|---|---|---|---|---|
| R-01 | Perilaku rendering beda WebKitGTK/WebView2/WKWebView saat porting | Tinggi | Tinggi | Suite lintas-platform sejak Phase 2; fitur tak bergantung perilaku engine spesifik; catat versi engine tiap laporan bug | Trigger: porting dimulai. Owner: Platform lead |
| R-02 | Tak ada ekstensi Chrome penuh → resistensi pengguna | Tinggi | Menengah | Komunikasi jujur; fitur built-in; evaluasi subset WebExtension berbasis data permintaan (pasca-1.0) | Trigger: sinyal menolak-migrasi. Owner: Product |
| R-03 | Scope creep: 30 fitur sebelum core stabil | Tinggi | Tinggi | MoSCoW mengikat; gate antar-fase; perubahan scope = keputusan terdokumentasi | Trigger: scope fase membengkak. Owner: TPM/Product |
| R-04 | Target RAM tak tercapai krn engine di luar kendali | Menengah | Tinggi | Optimasi app-layer (suspension/lazy); benchmark rutin; ekspektasi publik berbasis data | Trigger: baseline S3/S4 meleset. Owner: Performance lead |
| R-05 | Kerentanan dependensi Rust / engine upstream | Menengah | Tinggi | cargo-audit/deny di CI; pantau advisory; patch cepat ≤14 hari; batasi permukaan dependensi | Trigger: advisory critical. Owner: Security lead |
| R-06 | Bug/quirk upstream WebKitGTK memblokir fitur/kompatibilitas | Menengah | Menengah | Lacak+kontribusi upstream; workaround terisolasi; gate CEF bila kritis | Trigger: suite merah krn quirk. Owner: Compatibility lead |
| R-07 | Update & packaging Linux (Flatpak/AppImage/Arch) bermasalah | Menengah | Menengah | Packaging sejak Phase 4 spike (bukan tunggu Phase 6); rilis bertanda tangan; uji rollback | Trigger: runtime Flatpak WebKitGTK gagal. Owner: Release lead |
| R-08 | Kapasitas tim kecil vs luas cakupan PRD | Menengah | Tinggi | Prioritas ketat; MVP ditahan; komunitas open-source terarah | Trigger: fase molor beruntun. Owner: TPM |
| R-09 | Kepercayaan pengguna rendah terhadap browser baru | Menengah | Tinggi | Open-source penuh; audit eksternal pra-1.0; kebijakan privasi transparan; tanpa klaim berlebih | Trigger: temuan audit publik. Owner: Security/Product |
| R-10 | Servo belum siap produksi saat riset dituntaskan | Tinggi | Rendah | Riset terpisah kriteria sendiri; tak blokir MVP; hasil dipublish apa pun | Trigger: prototipe embed gagal kriteria. Owner: Architecture |
| R-11 | Kesalahan kepatuhan lisensi menghambat rilis publik | Rendah | Tinggi | cargo-deny allowlist; SBOM tiap rilis; kewajiban LGPL-2.1 didokumentasikan; review pra-publik | Trigger: lisensi di luar allowlist. Owner: Eng./legal |

## Risiko tambahan planning (temuan audit, belum di PRD)

| ID | Risiko | P | I | Mitigasi |
|---|---|---|---|---|
| R-12 | Multi-WebView Tauri masih feature `unstable`: API/lifecycle bisa berubah; resize/drag/suspend belum terbukti | Tinggi | Tinggi | Keputusan D-07; spike membuktikan lifecycle sebelum Phase 1; fallback: 1 WebView/jendela + jendela tab terpisah (UX setara) dievaluasi |
| R-13 | Churn API WebKitGTK antar generasi (6.0 menghapus sinyal lama, favicon pindah) | Menengah | Menengah | Kunci generasi D-08 di spike; adapter mengisolasi sinyal |
| R-14 | Harness E2E desktop di atas Tauri belum terverifikasi (Playwright PRD ≠ E2E Tauri) | Menengah | Menengah | Pemilihan harness bagian spike D-13; integration test Rust menutup sebagian |
| R-15 | Main-thread GTK vs Tokio bridging: create/destroy WebView memblokir/deadlock | Menengah | Tinggi | Uji di spike langkah 2; aturan arsitektur ARCH §2 (main thread milik engine) |

## Risiko penentu (PRD 13.2)

**R-03 scope creep, R-01 perbedaan engine lintas platform, R-09
kepercayaan.** Mitigasi strukturalnya sudah di PRD: gate fase, disiplin
MoSCoW, open-source transparan — bukan tempelan akhir.

## Risiko teknis tertinggi menurut planning (untuk final review)

1. R-12 + R-01 — lifecycle multi-tab di atas API unstable & divergensi engine.
2. R-06 — kompatibilitas WebKitGTK nyata (gate CEF).
3. R-04 — target performa bergantung engine di luar kendali.
4. R-15 — bridging main-thread/async dalam TabManager.
5. Klaim keamanan privat vs realita platform (forensik menentukan).
