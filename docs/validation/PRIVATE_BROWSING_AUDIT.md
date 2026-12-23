# Private Browsing Audit — v0.1.1 (Priority B, runtime)

Question: does a private tab leave unintended persistent application
data? Tested **at runtime beyond unit tests**, with a positive control
so that "nothing found" actually means something.

## Method

- Fresh isolated profiles (regular control vs private), seeded identically
  (one short seeding launch sets homepage to a local storage-test page;
  seeding visits DuckDuckGo only — disclosed noise, see History below).
- Test page (`http://127.0.0.1:8765/`) sets
  `localStorage['magnoa-storage-marker']` and a cookie on load.
- Private run: `MAGNOA_VALIDATION_PRIVATE=1` (first tab ephemeral via the
  engine incognito flag). Regular run: same page, normal tab.
- After kill, inspected: SQLite `history`, `session_snapshots`, profile
  file tree grep for the marker string (binary grep incl. engine-data
  localstorage/cache), and the full stderr log for URL+path leakage.

## Results

| Artifact | Regular (control) | Private | Verdict |
|---|---|---|---|
| localStorage marker on disk | **Found**: `engine-data/localstorage/http_127.0.0.1_8765.localstorage` + WebKitCache record | **Not found anywhere in profile** | Ephemeral context isolation works at runtime |
| History rows (storage page) | Present (2 rows incl. seed DDG) | Absent (only seed-run DDG row) | Private loads recorded nowhere |
| Session snapshot tabs | Storage-page tab persisted | `tabs: []` (private tab excluded structurally) | Restore cannot resurrect private tabs |
| Log lines with full URL+path | 0 | 0 | Host-only logging verified (F2 fix) |
| Downloads from private tab | — | File saved in Downloads (explicit user action); **DB rows: 0**; history: none | F3 fix verified (regular control: completed DB row) |

## Caveats (what this audit does *not* prove)

- Isolation relies on WebKitGTK's ephemeral/incognito context as exposed
  by Wry/Tauri. We verified artifacts, not the engine's internals.
- In-memory traces (RAM, swap, core dumps, other-process inspection)
  were out of scope and are not claimed clean.
- Cache timing/shared-process artifacts at OS level were not measured.
- The seeding launch leaves a DuckDuckGo history row in both profiles;
  the storage-page assertions above are exact for the audited page.
- Permission grants: a user explicitly granting a permission from a
  private tab would store an origin grant (by design, revocable in
  Privacy Center). Origin strings alone were not treated as browsing
  history in this audit.

## Verdict

Private browsing passes its runtime artifact audit for this build:
no history, snapshot, site-storage, cache-record, download-history, or
log traces of the private visit persist in the profile. This is a
bounded empirical result for v0.1.1 on WebKitGTK 4.1 — not a blanket
"forensic privacy" guarantee, and docs/UI must keep saying private mode
protects local session data only (it does not hide traffic from ISPs,
networks, or visited sites).
