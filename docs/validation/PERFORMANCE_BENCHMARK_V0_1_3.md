# Performance Benchmark — v0.1.3

## Environment

- Host: EndeavourOS
- Kernel: 7.3.9-arch1-1
- Architecture: x86_64
- WebKitGTK: 2.54.5
- Binary: `Magnoa_0.1.1_amd64.AppImage`
- AppImage SHA-256:
  `638ae87277dcd471f5812c56057899f72c5e94ebbf2b037f2dac3f1a015113d3`
- Test page: local HTTP page via benchmark HTTP server
- Memory: aggregate descendants, RSS/PSS from `/proc/*/{status,smaps_rollup}`
- Runs: three tab memory runs per supported scenario

## Startup

Three AppImage runs of start-to-first-page-Finished:

| Run | Seconds |
|---:|---:|
| 1 | 0.529609 |
| 2 | 0.513030 |
| 3 | 0.534706 |

Median: **0.529609 s**; minimum: **0.513030 s**; maximum: **0.534706 s**.

This is the local benchmark page under the available environment, not a
network-site cold-start benchmark.

## Tab memory

| Tabs requested | Loaded | Runs PSS MB | Median PSS | Runs RSS MB | Median RSS | Processes |
|---:|---:|---|---:|---|---:|---:|
| 1 | 1 | 271.2, 272.8, 276.8 | 272.8 | 851.7, 853.4, 861.5 | 853.4 | 5 |
| 5 | 5 | 366.6, 375.2, 374.8 | 374.8 | 1532.1, 1541.0, 1540.2 | 1540.2 | 9 |
| 10 | 10 | 502.3, 493.3, 493.0 | 493.3 | 2406.2, 2397.8, 2392.9 | 2397.8 | 14 |
| 20 | 10 | 482.4, 492.7, 486.8 | 486.8 | 2389.6, 2401.3, 2391.9 | 2391.9 | 14 |

20 requested tabs did **not** produce 20 tabs. The existing validation
hook clamps `MAGNOA_VALIDATION_TABS` to 1–10 (`apps/desktop/src-tauri/src/lib.rs`);
the 20 run therefore loaded 10 and is not a 20-tab result.

## Shell-only/suspension/close/resume

Not established as requested:

- Shell-only baseline could not be separated because normal app startup
  creates/opens a tab.
- Suspension/resume/close recovery were not freshly benchmarked in this
  milestone.
- CPU idle and 20-tab process/per-process figures remain incomplete.

These are blockers, not passes.
