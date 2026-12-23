# Security Policy

## Reporting a vulnerability

Report privately to the maintainers (repository security contact to be
published with the first public release; until then, open a private
security advisory on the project forge). Targets from PRD 6.10:
acknowledge/triage within **3 business days**, fix critical issues within
**14 days**, coordinated disclosure after a patch is available. Credit for
reporters is optional.

Do not open public issues for unpatched vulnerabilities.

## Security posture of v0.1.0 (honest scope)

Implemented and tested:

- Typed, allowlisted IPC between shell and core; unknown commands are
  rejected by Tauri. The frontend holds no policy, SQL, or filesystem
  access.
- Permissions default to **deny**; remembered grants are stored per
  origin/kind in SQLite and revocable in the Privacy Center.
- HTTPS-first upgrades and tracker-domain blocking at navigation level;
  third-party-cookie policy is modeled in `privacy-engine` (engine-level
  cookie control per site depends on platform adapter work).
- Downloads are risk-classified, filenames sanitized, and files are
  never auto-executed.
- Logs are redacted (hostnames/event kinds only — no full URLs, bodies,
  or sensitive headers) and written to stderr only.
- Dependency licenses/SBOM are generated per release
  (`docs/release/`); `cargo audit` in CI is planned (see
  `docs/planning/TESTING_QA_PLAN.md`) — not yet wired in CI.

Not yet guaranteed (do not rely on these claims):

- **Not** a complete site-isolation/sandbox guarantee beyond what
  WebKitGTK provides per process; engine sandbox behavior was not
  independently audited in v0.1.0.
- Private tabs protect local session data; they do **not** hide traffic
  from ISPs, network operators, or visited sites.
- No anti-fingerprinting claim is made (PRD positions it P2, engine-
  dependent).
- Release signing/update verification (PRD 12.3) is designed but not yet
  implemented; v0.1.0 builds are unsigned developer builds.
- No external security audit has been performed yet (planned before 1.0,
  PRD 6.4).

## Data handling commitments (PRD 6.5)

Browsing data stays on the device by default; no accounts are required;
no invasive telemetry exists; history/bookmarks/permissions are deletable
from the UI at any time.
