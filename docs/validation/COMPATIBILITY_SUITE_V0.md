# Browser Compatibility Suite v0

This suite defines reproducible checks, not a compatibility claim.
“Not run” is not a pass. Tests should use controlled fixtures plus a
bounded set of public sites whose results and dates are retained.

## Execution record

- Engine baseline: Tauri 2/Wry/WebKitGTK 4.1.
- Automated local smoke: navigation to DuckDuckGo and prior local HTTP
  fixture evidence.
- No broad public-suite run was performed for this milestone.

## Web platform

| ID | Objective | Procedure | Expected | Actual | Status | Known limitations |
|---|---|---|---|---|---|---|
| COMP-WEB-01 | HTML rendering | Load fixture with headings, lists, images, tables, semantics | Correct structure/text/images | Not run | Not run | Content may depend on external assets |
| COMP-WEB-02 | CSS layout | Load grid/flex/subgrid/container/responsive fixtures | No overlap at target viewports | Not run | Not run | WebKit feature support must be recorded |
| COMP-WEB-03 | Modern JavaScript | Run modules, async/await, fetch, optional chaining, classes | All assertions pass | Not run | Not run | Browser engine version matters |
| COMP-WEB-04 | DOM behavior | Create/update/remove nodes, events, mutation observer | DOM/events match assertions | Not run | Not run | — |
| COMP-WEB-05 | Navigation | Addresses, relative links, back/forward, reload | Correct URL/history/page state | Prior smoke/partial only | Partial | Interactive procedure pending |
| COMP-WEB-06 | History API | pushState, replaceState, popstate | URL/state synchronized | Not run | Not run | Tauri/Wry routing interaction |
| COMP-WEB-07 | Forms | Text/select/check/radio/file/validation/submission | Values and constraints correct | Not run | Not run | File access is user-mediated |
| COMP-WEB-08 | Cookies | Set/read attributes/SameSite/Secure | Attribute and policy semantics correct | Unit modeled; engine not complete | Partial | Public-site behavior not evidence |
| COMP-WEB-09 | Local storage | Set/read/remove/quota/events | Persistence and same-origin scope | Not run | Not run | Private/non-private distinction pending |
| COMP-WEB-10 | Session storage | Tab-origin persistence/clone semantics | Correct isolation and restore | Not run | Not run | Engine tab identity matters |

## Browser behavior

| ID | Objective | Procedure | Expected | Actual | Status | Known limitations |
|---|---|---|---|---|---|---|
| COMP-BEH-01 | HTTPS | Load valid HTTPS fixture | Certificate accepted; mixed content blocked/upgraded per policy | DuckDuckGo navigation smoke | Partial | Public cert/network variance |
| COMP-BEH-02 | Redirects | Test 301/302/303/307/308 and loops | Correct destination/history | Not run | Not run | — |
| COMP-BEH-03 | Error pages | 404, 500, DNS/TLS/connect failures | Honest error state; app remains usable | Prior 404 evidence | Partial | TLS UX not fully exposed |
| COMP-BEH-04 | Downloads | Save/extension/risk, cancel | File and UI state consistent | Prior unit/live partial | Partial | Pause/resume unsupported |
| COMP-BEH-05 | Media | HTML audio/video, seek/pause/fullscreen | Playback where codecs/platform permit | Not run | Not run | Codec/GPU variation |
| COMP-BEH-06 | Multiple tabs | Open/switch/close/reopen | Stable independent state | Prior 3-tab evidence | Partial | Interactive QA pending |
| COMP-BEH-07 | Background tabs | Navigate and timers/visibility | Engine lifecycle and visibility correct | Not run | Not run | Throttling expected |
| COMP-BEH-08 | Session restoration | Normal exit and forced termination | Non-private tabs restore per policy | Prior kill-9 evidence | Partial | Not re-run in this milestone |

## Security/privacy

| ID | Objective | Procedure | Expected | Actual | Status | Known limitations |
|---|---|---|---|---|---|---|
| COMP-SEC-01 | Permissions | Request each sensitive permission and deny/grant/revoke | Default deny; persistent choice only explicit | Unit tests/prior partial | Partial | Sync handler cannot await UI |
| COMP-SEC-02 | Private isolation | Private tab plus normal tab for cookies/storage/history/snapshot | Private state isolated/not persisted per policy | Prior audit; no fresh run | Partial | Private ≠ anonymous |
| COMP-SEC-03 | Website storage | Create storage/cookies, clear site data | Correct origin removal | Not run | Not run | Engine and app storage surfaces differ |
| COMP-SEC-04 | Tracker blocking | Load fixture/local ad and tracking endpoints | Navigation policy behaves; subresources limitations documented | Unit/navigation evidence | Partial | Subresource filtering not exposed |
| COMP-SEC-05 | Secure navigation | HTTPS-first and blocked insecure navigation | Policy consistent and disclosed | Navigation policy unit evidence | Partial | Public suite pending |

## Acceptance and reporting

For each public-site test record URL, date, desktop/backend, engine
version, network state, result, screenshot/log, and limitation. “Material
failure” requires a documented core user journey or stated security/data
property, not a cosmetic difference. No CEF gate should be inferred from
this suite until the ratified 20-test/site set and threshold are run.
