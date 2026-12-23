# Magnoa v0.1.4 Compatibility Execution Results

The existing 23-test suite was preserved; no tests were removed or
replaced by a smaller sample.

## Fresh evidence

Only launch/navigation smoke is fresh:

| ID | Status | Actual |
|---|---|---|
| COMP-BEH-01 | PASS (smoke only) | HTTPS DuckDuckGo navigation and page-load Finished |

This is not proof of broad HTTPS/certificate behavior.

## Full 23-test disposition

| ID | Status |
|---|---|
| COMP-WEB-01 | NOT RUN |
| COMP-WEB-02 | NOT RUN |
| COMP-WEB-03 | NOT RUN |
| COMP-WEB-04 | NOT RUN |
| COMP-WEB-05 | BLOCKED |
| COMP-WEB-06 | NOT RUN |
| COMP-WEB-07 | NOT RUN |
| COMP-WEB-08 | NOT RUN |
| COMP-WEB-09 | NOT RUN |
| COMP-WEB-10 | NOT RUN |
| COMP-BEH-01 | PASS (smoke) |
| COMP-BEH-02 | NOT RUN |
| COMP-BEH-03 | NOT RUN |
| COMP-BEH-04 | BLOCKED |
| COMP-BEH-05 | NOT RUN |
| COMP-BEH-06 | BLOCKED |
| COMP-BEH-07 | NOT RUN |
| COMP-BEH-08 | BLOCKED |
| COMP-SEC-01 | BLOCKED |
| COMP-SEC-02 | BLOCKED |
| COMP-SEC-03 | NOT RUN |
| COMP-SEC-04 | NOT RUN |
| COMP-SEC-05 | NOT RUN |

## Blocker

Controlled web fixtures and interactive browser UI procedures require a
controlled desktop session or browser automation tied to Magnoa. Process
logs and environment variables cannot establish DOM/storage/form/media/
permission/private/download behavior.
