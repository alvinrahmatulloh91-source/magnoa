# Updated Requirements Matrix — v0.1.2

This matrix records v0.1.2 evidence against existing planning; it does
not change PRD requirements or priorities.

| Area | Requirement | v0.1.2 status | Evidence |
|---|---|---|---|
| FR-01/02/05 | Tabs/navigation/session | Implemented/partial QA | Local smoke, prior 3-tab/restore evidence |
| FR-04 | Downloads | Partial | Pause/resume not exposed; prior live/unit evidence |
| FR-06/07 | Privacy/tracker/private | Partial | Navigation policy/unit; subresource/private forensics incomplete |
| FR-09 | Permissions | Partial | Default deny/unit; live UI prompt pending |
| FR-11 | Network/devtools | Partial/not exposed | Debug-only DevTools; network/cert unavailable |
| FR-20 | Signed updates | Design only | [Signed update trust model](../security/SIGNED_UPDATE_TRUST_MODEL.md) |
| NFR-04 | Rust security/dependency audit | Local pass; remote pending | Local cargo audit clean, no remote CI evidence |
| NFR-01/03 | Startup/idle CPU | Partial | Local 0.386 s prior, CPU prior 20 s; methodology deviations |
| NFR-02 | RAM 20 tab | Blocked definition | PSS measurements; no ratified 20-tab threshold |
| Linux packaging | AppImage | Local pass | 105.69 MiB AppImage built |
| Compatibility | Suite v0 | Defined/not broadly run | [Compatibility suite](../validation/COMPATIBILITY_SUITE_V0.md) |

Requirement status changes require reproducible evidence and owner
approval. “Partial” and “not run” are not equivalent to pass.
