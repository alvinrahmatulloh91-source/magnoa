# Performance Benchmark Report — v0.1.1 (Priority C)

Suite: `tests/benchmark/validation_bench.py` (self-contained: own local
HTTP server on an ephemeral port, throwaway profiles per scenario,
env-gated tab creation via the QA hook). Reproduce with:

```bash
cargo build --release -p magnoa        # or `pnpm tauri build --no-bundle`
pnpm --dir apps/desktop dev &          # shell dev server for cargo-built binaries
python3 tests/benchmark/validation_bench.py [path-to-binary]
```

## Environment & methodology

- Host: EndeavourOS, kernel 7.3.9-arch1-1, x86_64, 12 threads, 15 GiB RAM,
  KDE Wayland (real desktop, not Broadway — v0.1.0 numbers were Broadway).
- Binary: release, WebKitGTK 2.54.5 (webkit2gtk-4.1), Tauri 2.13.1.
- Test page: trivial local page (no network variance); startup measured
  from log timestamps `magnoa starting` → first tab page-load `Finished`.
- Memory: RSS and PSS summed over the main process **plus all descendants**
  (WebKitWebProcess/NetworkProcess). PSS is the meaningful figure with
  shared libraries; RSS double-counts shared pages per process.
- Tab scenarios settle 5 s after the last page finish (deviation from the
  PRD's 60 s settle — documented; values are post-load steady state).
- CPU: 20 s idle sample with live tabs (PRD S6 asks 5 min; shortened for
  this milestone — methodology deviation, flagged, not hidden).
- Sample counts: startup n=5 (median reported); tab scenarios n=1 each
  after full load (deterministic local page; treat as baseline, re-run
  for statistics).

## Results (2026-12-23, this host)

| Scenario | Result |
|---|---|
| Startup → first page finished | **median 0.386 s** (min 0.351 / max 0.435, n=5) — matches v0.1.0 Broadway baseline 0.385 s, now on real Wayland |
| 1 tab | RSS 987 MB · **PSS 360 MB** · 5 processes |
| 5 tabs | RSS 1781 MB · **PSS 533 MB** · 9 processes |
| 10 tabs | RSS 2753 MB · **PSS 717 MB** · 14 processes |
| Suspension (5 tabs, 30 s timeout) | PSS 531 → **352 MB (−34%)**, processes 9 → 5 (idle tab webviews destroyed by the 30 s pass) |
| Resume suspended tab | PSS 354 → 423 MB on resume, settling ≈370 MB (tab re-suspended later in the same run, as configured) |
| CPU idle (20 s, tabs live) | **0.05 % of one core** (sum over process tree) |

## Bottleneck analysis (measured, not assumed)

- Marginal cost per additional tab ≈ **40 MB PSS** even for a trivial
  page, and each tab adds exactly one WebProcess (network process is
  shared per engine context). The cost is WebKit **process baseline**,
  not page content — optimizing page handling cannot move this number;
  only fewer live webviews (suspension: −34 % PSS at 5 tabs) or shared
  contexts (rejected: shell/content context sharing would weaken
  isolation) can.
- Single-tab PSS (360 MB) includes **two** engine contexts (shell +
  content), i.e. two Web+Network process pairs. That duplication is
  inherent to the multiwebview shell design on this stack.
- The PRD KPI "idle RAM ≤300 MB" is defined on RSS; at 1 tab RSS is
  987 MB while PSS is 360 MB. The KPI as defined is unachievable with
  multi-process WebKitGTK — recommend redefining it in PSS terms
  (decision D-03/D-04, still open). Even in PSS terms we are at the
  boundary, not comfortably under it.

## Deviations from the PRD benchmark plan (explicit)

60 s settle and 5 min CPU samples were shortened (5 s / 20 s); S5 heavy
media and network-page scenarios were not run; real-desktop cold start
against network sites is covered only by the local-page runs above.
The suite structure supports extending all of these without changes to
the product.
