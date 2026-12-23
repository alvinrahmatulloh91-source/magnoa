# Compatibility Suite Execution Results — v0.1.3

The existing suite contains 23 tests. Full end-to-end execution requires
an interactive browser session and controlled fixtures. The 23 tests
were not replaced or reduced.

## Freshly executed

| ID | Environment | Expected | Actual | Status | Evidence |
|---|---|---|---|---|---|
| COMP-BEH-01 | AppImage/KDE Wayland environment; DuckDuckGo HTTPS | Valid HTTPS loads normally | Navigation requested HTTPS; page-load Finished | PASS (smoke only) | AppImage launch log |

## 23-test disposition

| ID | Status | Reason |
|---|---|---|
| COMP-WEB-01 | NOT RUN | Controlled HTML fixture procedure not completed interactively |
| COMP-WEB-02 | NOT RUN | CSS layout fixture/viewport capture not completed |
| COMP-WEB-03 | NOT RUN | JS assertions not completed in Magnoa UI |
| COMP-WEB-04 | NOT RUN | DOM fixture not completed interactively |
| COMP-WEB-05 | BLOCKED | Fresh address/back/forward/reload interactive run unavailable |
| COMP-WEB-06 | NOT RUN | History fixture not completed |
| COMP-WEB-07 | NOT RUN | Forms/file fixture not completed interactively |
| COMP-WEB-08 | NOT RUN | Cookie policy UI/engine behavior not fresh-executed |
| COMP-WEB-09 | NOT RUN | Local storage fixture not fresh-executed |
| COMP-WEB-10 | NOT RUN | Session storage fixture not fresh-executed |
| COMP-BEH-01 | PASS (smoke only) | Valid HTTPS public navigation reached Finished |
| COMP-BEH-02 | NOT RUN | Redirect fixture not executed |
| COMP-BEH-03 | NOT RUN | No fresh DNS/TLS/error/404 run |
| COMP-BEH-04 | BLOCKED | Interactive download result unavailable |
| COMP-BEH-05 | NOT RUN | Media fixture not executed |
| COMP-BEH-06 | BLOCKED | Interactive tab lifecycle unavailable |
| COMP-BEH-07 | NOT RUN | Background tab fixture unavailable |
| COMP-BEH-08 | BLOCKED | Fresh normal/forced session restore unavailable |
| COMP-SEC-01 | BLOCKED | Permission prompt/remember/revoke UI unavailable |
| COMP-SEC-02 | BLOCKED | Private isolation forensics unavailable |
| COMP-SEC-03 | NOT RUN | Website storage clear fixture unavailable |
| COMP-SEC-04 | NOT RUN | Subresource tracker fixture unavailable |
| COMP-SEC-05 | NOT RUN | HTTPS-first/public secure navigation fixture unavailable |

No broad compatibility claim is made. COMP-BEH-01 is a smoke pass, not
proof of broad HTTPS/certificate behavior.
