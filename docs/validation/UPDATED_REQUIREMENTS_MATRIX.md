# Updated Requirements Matrix — v0.1.1

## v0.1.3 verification update (2026-12-23)

| Area | Requirement | v0.1.3 status | Evidence |
|---|---|---|---|
| Repository/CI | Remote CI reproducible | Pass at two recorded commits | Remote CI final report |
| FR-01/02 | Tabs/navigation | Partial; interactive fresh QA blocked | AppImage smoke/previous evidence |
| FR-04 | Downloads | Partial | Existing limitations; fresh interactive blocked |
| FR-06/07 | Tracker/private | Partial | Unit/prior evidence; fresh forensic blocked |
| FR-09 | Permissions | Partial | UI prompt fresh QA blocked |
| FR-20 | Signed updates | Design only | Signed update trust model |
| NFR-01 | Startup | Partial measured | 3-run AppImage median 0.529609 s |
| NFR-02 | Memory | Partial; 20 tab blocked | 1/5/10 3-run PSS/RSS; hook cap 10 |
| NFR-03 | CPU idle | Blocked/not fresh | No completed v0.1.3 measurement |
| NFR-10 | AppImage | Smoke pass/portability partial | Launch and dependency inventory |
| Compatibility | 23 tests | 1 smoke pass, remainder not run/blocked | Execution results |
| Desktop QA | KDE Wayland/X11 | Blocked interactive; smoke pass | Interactive QA results |

The statuses above narrow v0.1.3 evidence only; they do not supersede
the baseline matrix below.

Snapshot of implementation status after the Validation & Hardening
milestone. Evidence: `DESKTOP_VALIDATION_REPORT.md`,
`SECURITY_HARDENING_REPORT.md`, `PRIVATE_BROWSING_AUDIT.md`,
`PERFORMANCE_BENCHMARK_REPORT.md`, `STABILITY_TEST_REPORT.md` (same folder).
Statuses: **Implemented** (runtime-proven) · **Partial** (works with stated
limits) · **Deferred** (designed, not built) · **Blocked** (needs decision/spike).

## Functional

| ID | Requirement | Status | Evidence / limit |
|---|---|---|---|
| FR-01 | Multi-tab (open/close/order/pin, restore) | Implemented* | *Interactive click QA pending (desktop checklist); engine paths runtime-proven incl. 3-tab screenshot, 30 activation cycles |
| FR-02 | Address bar + search engines | Implemented | Resolve/search unit-tested; navigations runtime-proven |
| FR-03 | Bookmarks/history in SQLite | Implemented | Runtime history rows; backup export/import unit-tested at storage level (no export UI yet) |
| FR-04 | Download manager | Partial | Queue/records/risk proven; pause/resume/progress not exposed by engine (honest error) |
| FR-05 | Session restore | Implemented | kill -9 → restore screenshot-proven |
| FR-06 | Tracker/cookie/HTTPS-first default | Partial | Navigation-level tracker + HTTPS upgrade runtime-proven; subresource filtering infeasible via Tauri API (spike needed) |
| FR-07 | Private window isolation | Implemented (bounded) | Runtime artifact audit clean; caveats in audit report. Multi-window private UI = private tabs in single window |
| FR-08 | Per-site protection, clear by range | Partial | Per-site levels + stats implemented; clear-data per-range at storage level (history clear UI exists; full clear-all-data UI pending) |
| FR-09 | Permissions default-deny/revocable | Partial | Policy+handler+revoke implemented; deny-first prompt flow (safe) — live site prompt pending manual QA |
| FR-10 | Devtools lazy toolkit | Partial | Panel exists; inspector debug-only; network/cert data not exposed by engine |
| FR-11 | Network inspector | Partial | **Blocked by engine API** — no fabricated entries; DNS/JSON tools work |
| FR-12 | Groups/vertical tabs/split-screen | Partial | Domain groups unit-tested; UI for groups/vertical/split **not built** |
| FR-13 | Workspaces | Partial | Domain model unit-tested; UI/state wiring not built |
| FR-14 | Settings | Implemented | Theme/search/homepage/suspension persist + apply (runtime) |
| FR-15 | Optional E2E sync | Deferred | No protocol designed (P2) |
| FR-16 | Multi-profile | Partial | Profile storage layout + isolation exist; profile-switching UI not built |
| FR-17 | Backup export/import | Partial | Versioned JSON export/import proven at storage layer; no UI yet |
| FR-18 | i18n ID/EN | Partial | Strings not yet externalized into catalogs |
| FR-19 | Accessibility | Partial | Keyboard shortcuts/focus/reduced-motion implemented; WCAG audit + AT-SPI validation pending |
| FR-20 | Signed updates + rollback | **Deferred (by instruction)** | Trust model/key custody (D-06) must be designed first; unsigned builds only |
| FR-21 | Redacted diagnostics | Implemented | Host-only logs runtime-verified (F2); manual export = stderr capture by user |

## Non-functional

| ID | Requirement | Status | Evidence / limit |
|---|---|---|---|
| NFR-01 | Cold startup ≤3 s | Implemented (measured 0.386 s median, local page, Wayland) | Real-network cold start not measured |
| NFR-02 | 20-tab RAM below threshold | **Blocked (definition)** | Threshold never set (D-04); RSS-defined KPI unachievable (PSS 717 MB @10 tabs) — recommend PSS redefinition |
| NFR-03 | Idle CPU ≤2 % (5 min) | Partial | 0.05 % of one core over 20 s sample (shortened vs PRD 5 min) |
| NFR-04 | No undocumented unsafe; audits | Partial | No `unsafe` in first-party crates (grep-verifiable); cargo-audit wired in CI, first remote run pending |
| NFR-05 | No browsing data egress by default | Implemented (by design+code audit) | No telemetry/accounts exist; filter/DoH update channels not yet built (would need review) |
| NFR-06 | Crash <1 % sessions | Not measurable yet | No crash reporting/opt-in population; stability runs crash-free |
| NFR-08 | Portability (no platform assumptions in core) | Partial | Core crates platform-free (unit-tested headless); Win/macOS adapters unbuilt |
| NFR-09 | Crate modularity + CI tests | Implemented | CI workflow added (fmt/clippy/test/typecheck/build); remote run pending |
| NFR-10 | Linux package + signed updates | Partial | AppImage builds/runs/reproducible; signing deferred (FR-20) |
| NFR-11/12 | A11y / i18n audits | Partial | See FR-18/19 |
| NFR-13 | Diagnostic privacy (7-day retention) | Partial | Redaction proven; on-disk log retention n/a (stderr only, no log files written) |
| NFR-14 | Security patch ≤14 days | Process defined | Disclosure policy in SECURITY.md; no incidents yet to measure |

## User stories delta since v0.1.0

US-01/02 (privacy default + dashboard) — implemented at navigation level.
US-03 (private) — runtime-audited. US-04/05 — partial (engine limits).
US-06 (lazy toolkit) — panel exists; resource-at-closed proven by design
(no processes started for panel; inspector is engine-owned when opened).
US-07/08 — suspension runtime-proven (−34 % PSS); groups/workspace UI pending.
US-09 — kill-9 restore proven.
