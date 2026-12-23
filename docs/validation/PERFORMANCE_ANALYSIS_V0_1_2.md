# Performance Analysis — v0.1.2

## Source measurements

The v0.1.1 PSS measurements were:

| Tabs | PSS |
|---|---:|
| 1 | 360 MB |
| 5 | 533 MB |
| 10 | 717 MB |

No independent rerun was performed in this milestone. Treat them as
v0.1.1 host-specific evidence, not universal targets.

## Shell baseline and tab overhead

Single-tab PSS includes the application shell plus engine contexts and
processes. The prior report attributes the roughly 40 MB marginal PSS
cost per additional tab to WebKit process baseline for trivial pages.
That inference is supported by process/tab structure but should not be
presented as a full causal attribution without per-process sampling:

1. Total PSS alone cannot distinguish shell, shared engine, WebProcess,
   NetworkProcess, GPU, renderer libraries, and site allocations.
2. Shared-library PSS and process sampling affect totals.
3. Site content and codecs differ from the trivial local fixture.

Per-tab overhead estimate:

- 1→5: (533-360)/4 = 43.25 MB/tab average
- 5→10: (717-533)/5 = 36.8 MB/tab average
- Overall 1→10: 39.67 MB/tab average

These are aggregate deltas, not a guaranteed “tab cost.”

## WebKit sharing

The prior architecture indicates one WebProcess per live tab and shared
NetworkProcess per context, with shell and content contexts separate.
This explains why process count rises less than tab count, but not all
PSS behavior. A per-process PSS breakdown and smaps/cgroup attribution
is required before optimization claims.

## Suspension

Prior 5-tab evidence: PSS 531→352 MB (−34%), processes 9→5 after the
30-second suspension pass. The implementation destroyed idle tab
webviews, so the reclamation is consistent with live engine object/
process reclamation plus settling. This should be distinguished from
OS page-cache and kernel reclaim: PSS is not identical to RSS or
resident reclaim.

Unverified in the source milestone:

- OS-visible RSS and PSS after suspension;
- exact time to reclaim and re-suspend;
- memory after resume and after 60-second settle;
- memory after closing tabs;
- long-running repeated suspend/resume/close cycles;
- shell-only baseline and engine-process decomposition.

## Resume and close behavior

Prior resume estimate: 354→423 MB PSS, settling ≈370 MB. This is
consistent with engine process recreation but is not enough to prove
expected reuse or leaks. Close-tab memory must be measured repeatedly;
process shutdown/GTK/WebKit delayed cleanup can make a one-shot result
misleading.

## Recommended next measurement

Use the existing benchmark where possible, but add:

- shell-only launch;
- shell + idle content process baseline;
- 1/5/10 trivial-page tabs;
- per-process PSS and process identity;
- 5/15/60-second settle points;
- suspend, resume, close, and 30-minute/2-hour soak;
- RSS and PSS with shared-code caveat;
- real representative pages and media in a separate report.

For each point use at least 3 runs on a frozen OS/kernel/WebKit
configuration and report median/min/max.

## Conclusions

- Measured PSS sequence shows total memory increasing with live tabs,
  but not sufficient evidence to isolate website vs engine.
- Suspension appears to reclaim substantial PSS in prior 5-tab test.
- No unsupported optimization claims: targeted raw engine changes,
  shared contexts, process pooling, or content unload need measured
  tests and isolation trade-off review.
