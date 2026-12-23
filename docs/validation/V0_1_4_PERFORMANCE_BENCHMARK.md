# Magnoa v0.1.4 Performance Benchmark

## Environment

- EndeavourOS; kernel 7.3.9-arch1-1; x86_64.
- WebKitGTK 2.54.5.
- Updated v0.1.1 AppImage (105.69 MiB).
- Local trivial HTTP benchmark page.
- 5-second settle.
- Aggregate descendant `/proc` RSS/PSS and process count.
- Three runs per scenario.

## Results

| Tabs loaded | PSS runs MB | PSS median | RSS runs MB | RSS median | Processes |
|---:|---|---:|---|---:|---:|
| 1 | 272.4, 272.5, 269.4 | 272.5 | 730.1, 727.7, 727.7 | 727.7 | 5 |
| 5 | 369.3, 366.1, 376.1 | 369.3 | 1309.2, 1301.3, 1323.1 | 1309.2 | 9 |
| 10 | 505.9, 507.6, 502.4 | 505.9 | 2060.5, 2070.2, 2061.1 | 2061.1 | 14 |
| 20 | 723.3, 732.1, 730.2 | 730.2 | 3518.4, 3528.3, 3520.5 | 3520.5 | 24 |

All 20 requested runs loaded 20 tabs, resolving the v0.1.3 limitation.
The benchmark is for a trivial local page and not representative of
realistic pages/media.

## Not completed

- Shell-only baseline;
- CPU idle;
- suspension/resume/close/soak;
- per-process and proportional-set-size decomposition;
- startup rerun for this exact build;
- repeated-run realistic page/media workload.
