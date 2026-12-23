# Magnoa v0.1.6 — Desktop Integration & Lifecycle Validation Plan

Planning status: APPROVED FOR PLANNING ONLY. No implementation execution
has started. No implementation code is to be changed under this phase.

Environment-readiness update:

- An active KDE Plasma Wayland session has been identified.
- ydotool was installed and its user daemon is active; its input correctness
  is not yet proven for Magnoa and must pass a known-target smoke.
- Native KDE X11 was not identified.
- KVM is available, but a dedicated desktop VM is not provisioned.

## 1. Repository and milestone audit

Repository: <https://github.com/alvinrahmatulloh91-source/magnoa>

The current checkout is valid Git, `main` tracks `origin/main`, and the
working tree was clean at the v0.1.5 planning audit. Remote CI evidence
is not assumed from local checks: v0.1.4 and v0.1.5 have recorded
successful GitHub Actions runs.

Preserve implementation baseline: v0.1.1, Tauri 2 + Wry + WebKitGTK
4.1, React/TypeScript frontend, Linux-first, AppImage. Do not change the
product version solely because an engineering milestone is named.

## 2. Completed v0.1.5 evidence; do not repeat unnecessarily

- Remote CI succeeded.
- 44 Rust unit tests passed in workspace execution.
- Frontend typecheck/build passed.
- Standalone AppImage build and smoke evidence exists.
- Self-contained benchmark server replaced dev-server dependency.
- Shell-only, 1, 5, 10, and 20-tab scenarios ran three independent runs.
- 20 tabs loaded in all 20-tab runs.
- COMP-BEH-01 passed as narrow HTTPS navigation smoke.
- COMP-BEH-03 passed as limited automated 404/500 navigation smoke.

Do not rerun these merely for a milestone boundary. Repeat only when the
method/build/environment changes enough to invalidate comparability.

## 3. Remaining validation gaps

| Gap | Current status | v0.1.6 treatment |
|---|---|---|
| Controlled Linux desktop QA | BLOCKED | Obtain a genuine controlled KDE session or approved workstation/VM |
| Navigation/tab interaction | BLOCKED interactive | Human-run or supported desktop automation |
| Downloads | BLOCKED/partial prior | Controlled fixture and UI link click |
| Permissions | BLOCKED/partial prior | Controlled local permission fixture |
| Private browsing | BLOCKED fresh | Storage/history/cookie/disk isolation audit |
| Session restore | Prior evidence only | Fresh normal/forced-run in controlled session |
| Suspension/resume | BLOCKED fresh | Configured timeout; before/after process and memory |
| Normal shutdown | BLOCKED fresh | Close window/process/profile state |
| Abnormal recovery | BLOCKED fresh | Controlled termination and relaunch |
| Realistic website/media workload | NOT RUN | Fixed, consented workload and local media |
| Memory closure/suspension recovery | NOT RUN fresh | Before/after close/suspend/resume |
| Native X11 | UNAVAILABLE | Native KDE X11 session or block honestly |

Historical v0.1.5 evidence and statuses remain in place. NOT RUN and
BLOCKED must not become PASS through process logs or assumptions.

## 4. Desktop QA environment strategy

### 4.1 Existing KDE Wayland session

- Feasibility: potentially the target environment.
- Reproducibility: moderate, depends on host state and desktop policies.
- Security: highest exposure if running on a shared/primary workstation.
- Desktop automation: Wayland input restrictions apply; installing
  ydotool/wtype alone is not sufficient and may require compositor,
  portal, virtual-input, or permission setup.
- Recommendation: use only an isolated QA user/session with
  evidence capture and a documented input mechanism; do not claim a
  session is controlled merely because env variables exist.

### 4.2 Native KDE X11 session

- Feasibility: best if KDE Plasma supports a genuine X11 session.
- Reproducibility: moderate/high on fixed VM/workstation.
- Security: X11 has broader input/display exposure; QA VM isolation helps.
- Caveat: Xwayland child of Wayland is not native X11.
- Recommendation: preferred for native X11-specific evidence, not for
  Wayland parity.

### 4.3 Dedicated Linux VM

- Feasibility: high for Wayland or X11 with virtual GPU/display setup.
- Reproducibility: high if snapshot, CPU/RAM/disk, OS/kernel and packages
  are frozen.
- Security: good isolation; downloads/files can be contained.
- Cost: VM licensing usually low; GPU/media/3D fidelity may differ.
- Caveat: DMABUF/GPU behavior and media acceleration may not match host.
- Recommendation: strong controlled option, but do not extrapolate VM
  GPU/DMABUF findings directly to bare metal.

### 4.4 Dedicated QA workstation

- Feasibility: high for bare-metal KDE Wayland/X11.
- Reproducibility: high with provisioning and frozen images.
- Security: good with isolated accounts/network; potential cost of hardware.
- Cost: highest, but strongest evidence for target desktop behavior.
- Recommendation: preferred for final bare-metal gate if hardware is available.

### 4.5 Supported desktop automation infrastructure

Candidate mechanisms must be evaluated rather than assumed:

- human-operated documented run + screenshot/log capture;
- compositor-approved assistive/virtual input;
- remote desktop to a dedicated session;
- vendor/enterprise UI automation integrated with KDE/Wayland;
- application-internal QA hooks for lifecycle automation.

Synthetic input tools must not be declared sufficient based on install
alone. They require portal/compositor policy, seat/permission, and
correctness checks. No tool should collect unrelated on-screen data.

## 5. Recommended environment decision

No environment can be selected as proven from this planning session:

- if a genuine controlled KDE Wayland session is available: prioritize it;
- if native KDE X11 is required: use a genuine X11 session, not Xwayland;
- if neither is controllable: dedicated Linux VM is the next fallback;
- bare-metal dedicated workstation is the strongest final evidence.

Final recommendation should be owner-approved based on cost and access.

## 6. Lifecycle testing plan

Execute only after environment approval. Preserve existing evidence.

### Navigation and tabs

- launch from standalone AppImage;
- address bar entry, Enter, HTTPS/HTTP/redirect;
- open/close/reopen tabs;
- switch via UI and shortcuts;
- navigation history back/forward/reload;
- compare application state and logs.

### Downloads

- controlled benign download;
- controlled risky fixture;
- verify save location, UI state/risk metadata and cancel behavior;
- pause/resume remains limited only if public engine surface supports it;
  do not fake unsupported state.

### Permissions

- local controlled camera/microphone/location/notification fixtures;
- deny default, grant/revoke/remember behavior;
- verify Privacy Center and reload behavior;
- avoid real services/secrets.

### Private browsing

- normal and private tabs in same session;
- cookies/site storage/history/session snapshots and disk artifacts;
- private tab close;
- state that private means local-session isolation, not anonymity.

### Restore

- normal window close;
- forced process termination;
- relaunch;
- verify non-private policy and private exclusion.

### Suspension/resume

- fixed idle timeout;
- observe process/webview destruction/recreation;
- resume tab and verify load/state;
- memory before/during/after suspension and resume.

### Shutdown/recovery

- normal close/process exit;
- SQLite/profile persistence;
- kill -9 and relaunch;
- crash/error logs and zombies/process cleanup.

## 7. Realistic workload benchmark plan

Keep v0.1.5 local fixture data separate. Add fixed profiles:

- 1 representative complex page;
- 5 mixed tabs;
- 10 mixed tabs;
- 20 mixed tabs;
- heavy media tab;
- media + multiple background tabs;
- long-run 30/60-minute soak.

Use consented public sites or local realistic fixtures. If public sites
are used, record date, URL, version, network, site consent/robots,
blockers and exact page state.

Minimum evidence:

- hardware/CPU governor/power mode/RAM/kernel/distro/GPU/driver;
- Tauri/Wry/WebKitGTK/GTK versions;
- display and session type;
- startup/page-complete time;
- aggregate RSS/PSS/process count;
- per-process PSS where feasible;
- CPU idle 5 minutes as PRD target basis;
- close/suspend/resume memory recovery;
- 3 runs minimum, preferably 10 for startup/latency.

Do not claim a workload result if fixture or network state is uncontrolled.

## 8. Test-to-requirement traceability

| Area | Compatibility IDs | PRD/requirements |
|---|---|---|
| Navigation/history | COMP-WEB-05/06, COMP-BEH-01/02/03 | FR-02/05 |
| HTML/CSS/JS/DOM | COMP-WEB-01/02/03/04 | Web platform compatibility |
| Forms/storage/cookies | COMP-WEB-07/08/09/10 | Web platform/storage; FR-06/07 |
| Downloads | COMP-BEH-04 | FR-04 |
| Media/background | COMP-BEH-05/07 | Browser behavior/performance |
| Tabs/restore | COMP-BEH-06/08 | FR-01/05 |
| Permissions/privacy | COMP-SEC-01/02/03/04/05 | FR-06/07/08/09 |
| Desktop/lifecycle | QA scenarios | FR-01/05, US-08/09 |
| Performance | benchmark scenarios | NFR-01/02/03 |

Any test status change requires evidence, environment, procedure, actual
result and known limitation.

## 9. Risks and dependencies

1. Genuine controlled KDE Wayland/X11 session unavailable.
2. Synthetic input tools do not bypass Wayland policy.
3. VM GPU/DMABUF/media behavior may differ from bare metal.
4. Public sites change and create non-reproducible evidence.
5. AppImage runtime/dependency behavior varies across distributions.
6. Session/profile/permission tests can modify user data; use throwaway
   profiles and download directories.
7. Screenshot capture can expose credentials/private data.
8. Native X11 automation may not represent Wayland behavior.
9. Browser engine/site behavior can change outside Magnoa control.
10. No desktop QA harness approval means UI evidence remains blocked.

## 10. Expected v0.1.6 documentation

- `V0_1_6_RELEASE_CONFIDENCE_REPORT.md`
- `V0_1_6_DESKTOP_INTEGRATION_QA_RESULTS.md`
- `V0_1_6_COMPATIBILITY_EXECUTION_RESULTS.md`
- `V0_1_6_LIFECYCLE_STABILITY_REPORT.md`
- `V0_1_6_REALISTIC_WORKLOAD_BENCHMARK.md`
- `V0_1_6_DESKTOP_ENVIRONMENT_STRATEGY.md`
- `V0_1_6_REQUIREMENTS_MATRIX.md`
- `V0_1_6_KNOWN_LIMITATIONS.md`

Root `KNOWN_LIMITATIONS.md` should only be synchronized after evidence,
not from planning assumptions.

## 11. Execution gates

Before execution:

- owner approves a desktop QA environment;
- owner approves tool/VM/workstation and data-handling method;
- QA profile/download dir is isolated;
- benchmark fixture and public-site policy are frozen;
- screenshots/log retention and redaction are defined.

At closure:

- report actual desktop QA pass/fail/block;
- report lifecycle/restore/recovery;
- report realistic workload and limitations;
- update 23 compatibility IDs without altering/removing them;
- list critical risks and owner decisions;
- do not claim beta readiness solely from CI.

Major architecture/engine migration and signed updater remain out of scope.
