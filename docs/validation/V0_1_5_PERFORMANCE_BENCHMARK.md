# Magnoa v0.1.5 — Performance Benchmark

## Environment

- EndeavourOS, kernel 7.3.9-arch1-1, x86_64.
- WebKitGTK 2.54.5.
- Tauri 2.13.1.
- Updated standalone AppImage, 105.69 MiB.
- Local HTTP fixture in `validation_bench.py`; no separate development
  server or external fixture dependency.
- 5-second settle.
- Three independent runs per scenario.

## Results

| Scenario | PSS runs MB | PSS median | RSS runs MB | RSS median | Process runs |
|---|---|---:|---|---:|---|
| Shell-only | 228.5, 221.2, 249.6 | 228.5 | 469.9, 462.8, 491.3 | 469.9 | 3,3,3 |
| 1 tab | 305.3, 306.2, 310.1 | 306.2 | 752.5, 758.6, 766.5 | 758.6 | 5,5,5 |
| 5 tabs | 392.9, 401.7, 410.9 | 401.7 | 1332.7, 1340.7, 1353.6 | 1340.7 | 9,9,9 |
| 10 tabs | 537.0, 534.6, 531.9 | 534.6 | 2093.7, 2095.3, 2074.3 | 2095.3 | 14,14,14 |
| 20 tabs | 751.1, 749.7, 739.0 | 749.7 | 3527.0, 3525.3, 3521.8 | 3525.3 | 24,24,24 |

All 20 requested runs loaded 20 tabs. The fixture is trivial and
self-contained. Results are not representative of realistic sites,
media, or shell-only startup on other hardware.
