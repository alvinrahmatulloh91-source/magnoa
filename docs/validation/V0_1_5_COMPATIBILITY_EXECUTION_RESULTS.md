# Magnoa v0.1.5 — Compatibility Execution Results

The original 23 test IDs/statuses are preserved. PASS means narrow
evidence only.

| ID | Status | Actual/evidence |
|---|---|---|
| COMP-WEB-01 | NOT RUN | Controlled fixture/DOM display procedure unavailable |
| COMP-WEB-02 | NOT RUN | Controlled CSS layout procedure unavailable |
| COMP-WEB-03 | NOT RUN | JS assertions unavailable |
| COMP-WEB-04 | NOT RUN | DOM fixture unavailable |
| COMP-WEB-05 | BLOCKED | Navigation UI requires controlled desktop |
| COMP-WEB-06 | NOT RUN | History fixture unavailable |
| COMP-WEB-07 | NOT RUN | Form fixture unavailable |
| COMP-WEB-08 | NOT RUN | Cookie engine/UI procedure unavailable |
| COMP-WEB-09 | NOT RUN | Local storage fixture unavailable |
| COMP-WEB-10 | NOT RUN | Session storage fixture unavailable |
| COMP-BEH-01 | PASS (smoke) | Prior HTTPS navigation reached Finished |
| COMP-BEH-02 | NOT RUN | Redirect fixture unavailable |
| COMP-BEH-03 | PASS (automated navigation smoke) | 404 and 500 fixture navigations reached page-load Finished and app stayed alive |
| COMP-BEH-04 | BLOCKED | Download link/UI procedure unavailable |
| COMP-BEH-05 | NOT RUN | Media fixture unavailable |
| COMP-BEH-06 | BLOCKED | Interactive tabs unavailable |
| COMP-BEH-07 | NOT RUN | Background-tab fixture unavailable |
| COMP-BEH-08 | BLOCKED | Fresh normal/forced restore unavailable |
| COMP-SEC-01 | BLOCKED | Permission UI unavailable |
| COMP-SEC-02 | BLOCKED | Private-isolation forensics unavailable |
| COMP-SEC-03 | NOT RUN | Website storage clearing unavailable |
| COMP-SEC-04 | NOT RUN | Subresource fixture unavailable |
| COMP-SEC-05 | NOT RUN | Secure navigation fixture unavailable |

COMP-BEH-03 is navigation resilience evidence, not proof that Magnoa
presents a specific engine error page or exposes every HTTP status.
