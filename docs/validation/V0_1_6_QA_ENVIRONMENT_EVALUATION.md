# Magnoa v0.1.6 — QA Environment Evaluation

Planning/evaluation status: **REVISE**
Provisioning status: **NOT APPROVED / NOT STARTED**

No packages, VM, snapshot, or browser/implementation changes are made by
this document.

## Executive decision

The dedicated Linux desktop VM is the preferred candidate for v0.1.6
controlled QA because it provides isolation and repeatability. It is not
selected for provision until the owner approves this design and resource
requirements.

Current evidence is insufficient to approve VM provisioning immediately:

- KVM hardware exists, but desktop VM tooling is not installed.
- Host disk has limited headroom (about 20 GB free in the audited root
  filesystem).
- Existing KDE Wayland automation is blocked by window identity/focus
  verification.
- Native KDE X11 is not available in the host session.

Decision: **REVISE**. Approve VM design in principle with the resource,
storage, and acceptance gates below; obtain explicit owner approval
before provisioning.

## 1. Environment options

| Option | Security/reproducibility | Desktop fidelity | Cost | Current status | Recommendation |
|---|---|---|---|---|---|
| Dedicated QEMU/KVM Linux desktop VM | High isolation; snapshot rollback; frozen guest | Wayland/X11 behavior may differ due virt GPU/network/display | Moderate host resources | Feasible; tooling not installed; not provisioned | Preferred candidate, pending approval |
| Genuine native KDE X11 | Moderate/high if session/device fixed | Native X11 but not Wayland; host/VM dependent | Low if session exists | Not identified | Only for X11 evidence |
| Existing KDE Wayland host | Lower isolation; strong bare-metal fidelity | Target compositor/host | Low | Active but known-target automation blocked | Secondary bare-metal option |
| Other approved infrastructure | Depends on platform | Remote/enterprise tooling can differ | TBD | Not identified | Evaluate only with owner approval |

Docker containers are not treated as a desktop QA VM substitute: they do
not themselves provide the Wayland/X11 compositor, input, GPU, and desktop
session fidelity required.

## 2. Proposed VM architecture

### Guest distribution

Candidate: **stable Fedora KDE Plasma Desktop edition**, with the exact
release and package set frozen for the run. Fedora KDE provides an
accessible KDE Plasma Wayland/X11 packaging route, but the availability
of a native X11 session and exact package versions must be verified after
provisioning rather than assumed.

Alternative: EndeavourOS/Arch KDE offers closer host parity but rolling
packages make reproducibility harder. It may be selected only if closer
host package parity is more important than a stable guest.

### Desktop

- KDE Plasma with both:
  - Wayland session;
  - a genuine native X11 session if the chosen guest/distribution
    installer provides one.
- Xwayland must remain identified separately and must not be labeled
  native X11.
- One primary display initially, fixed 1920x1080@60 if supported.
- HiDPI off for initial repeatability unless HiDPI is a test variable.

### Virtual display and GPU

- Primary initial display: virtio-GPU + VGA/virtio display using the
  guest's supported QEMU/virtio stack.
- QXL/SPICE is not assumed to provide better WebKitGPU/DMABUF behavior;
  selection is based on guest compatibility and stability.
- GPU acceleration is virtual/software-dependent and must be labeled.
- No bare-metal GPU interpretation will be inferred from VM measurements.

### Input automation

Phase 1: human-operated SPICE/console smoke and desktop evidence.

Phase 2: only after a known-target window/focus mechanism is proven:

- KDE-native or compositor-approved automation;
- wtype/Wayland virtual keyboard inside guest, if supported;
- ydotool only with a documented daemon/socket/uinput policy;
- remote desktop automation only if the guest and protocol preserve the
  actual desktop session/focus and are validated separately.

Exit code 0 or daemon/socket presence is not proof of successful input.

### Remote desktop

- SPICE console is the primary option for manual desktop fidelity.
- SSH is permitted for logs, process state, and non-interactive checks.
- RDP/VNC may be considered only as an automation transport if owner
  approval covers the protocol and input fidelity.
- Remote desktop must not be conflated with the guest compositor session.

### Shared folders and test artifacts

- Prefer read-only virtiofs/9p/SPICE shared folders for test fixtures
  and signed, expected AppImage artifacts.
- Keep QA profile/download directories guest-local or explicitly isolated
  guest storage.
- Host shared folders must not be used for secrets or personal data.
- Validate that guest writes do not escape intended directories.

### Snapshot and rollback

- Clean baseline snapshot.
- Snapshot after OS/package freeze and Magnoa installation.
- Snapshot before permission/profile isolation tests.
- Use named rollback points and record guest state.
- Revert with a documented snapshot reset between independent runs.

## 3. Resource allocation recommendation

Audited host:

- 15 GiB RAM;
- /dev/kvm available;
- about 20 GB free in root filesystem.

Initial recommendation:

| Resource | Recommendation | Limit/gate |
|---|---:|---|
| vCPU | 4 | Do not exceed 50% of visible host CPUs; verify no host contention |
| RAM | 6 GiB | Use 8 GiB only if host available memory remains adequate |
| System disk | 40 GB sparse qcoc2 | 20 GB free is insufficient for uncontrolled fixed allocation; require approved storage cleanup/free space |
| Additional QA disk | 10-20 GB if needed | Test downloads/profile; not required for baseline |
| Display | 1920x1080 initially | Fixed guest mode; one display |
| Snapshot storage | External/allocated host capacity | Confirm space before snapshot chain |

A 40 GB sparse disk does not consume 40 GB immediately, but 20 GB free
plus snapshots/build caches is still a provisioning risk. Confirm sufficient
headroom or clean/relocate VM storage before approval.

Do not provision VM from this planning state.

## 4. Host and guest benchmark fidelity

VM results must be labeled as virtualized and not combined with:

- existing bare-metal KDE Wayland benchmark values;
- bare-metal GPU/DMABUF measurements;
- AppImage host runtime measurements;
- realistic workload data from different network/page states.

Known differences:

- CPU scheduling and virtualization overhead;
- virtual GPU/software rendering;
- guest memory pressure and host balloon/cache behavior;
- disk I/O and shared-folder I/O;
- network/NAT/host bridge behavior;
- Wayland/X11 compositor and input stack;
- WebKitGTK runtime and process model;
- AppImage bundle contents and host libraries;
- codec/media/GPU acceleration availability.

A separate VM baseline must record guest OS/kernel, KDE/KWin, GPU, display
mode, CPU/RAM/disk, WebKitGTK/Tauri/Wry/GTK, network, and snapshot.

## 5. Automation validation criteria

For window identity:

- exact process and title/app class match;
- compositor/window enumeration or a KWin-native, repeatable window
  identity mechanism;
- no match ambiguity/false activation;
- window PID/handle and title are recorded.

For activation:

- window becomes active in the guest;
- pre/post active-window identity is verifiable;
- repeat activation twice independently.

For address-bar focus:

- known target text field/address bar receives focus;
- focus state is verifiable through a trusted guest mechanism;
- no unrelated application receives input.

For sentinel injection:

- a unique sentinel for each run is typed;
- sentinel is visibly present in Magnoa address bar/text target;
- sentinel appearance is verified independently of automation exit code;
- no personal or unrelated text is captured.

For local fixture navigation:

- sentinel is cleared;
- a controlled local HTTP URL is entered;
- navigation requested/completed logs match fixture;
- fixture page content is visible;
- screenshot and relevant logs are captured.

Repeatability:

- two independent runs minimum;
- fresh snapshot/run or documented cleanup;
- same window, focus, sentinel, URL and result;
- failure is BLOCKED if any target/focus/evidence criterion fails.

## 6. QA isolation

### Dedicated profile

- Guest-only Magnoa QA user/profile;
- throwaway profile directory;
- no personal browser profile or credentials;
- private test certificates/data only.

### Downloads

- dedicated guest Downloads directory;
- pre-create known clean state;
- verify no files outside test directory;
- remove test files according to cleanup policy.

### Test browser data

- controlled cookies/storage/session data;
- no real accounts;
- no production/private secrets;
- fixed local fixtures.

### Screenshot/log retention

- screenshots only after data review;
- redact URLs, titles, usernames and unrelated desktop content;
- store evidence outside the guest when approved;
- retain run ID/environment/result/known limitation;
- avoid personal/third-party site content.

### Cleanup

- restore/revert snapshot after run;
- clear QA profile/download/cache;
- delete temporary scripts/screenshots/logs containing test data;
- document retained evidence and retention period.

## 7. Native X11 and existing Wayland

Native X11:

- BLOCKED on current host;
- only genuine KDE X11 login session counts;
- Xwayland is not native X11.

Existing Wayland:

- secondary bare-metal option;
- known-target automation smoke is BLOCKED;
- not ready as controlled QA until window/focus/sentinel criteria pass;
- if a stable Wayland-native identity/focus mechanism is found, rerun
  the known-target smoke before lifecycle work.

Dedicated VM:

- preferred isolated candidate;
- must be provisioned and smoke-tested before QA;
- VM evidence is separate from bare-metal evidence.

## 8. Risks and limitations

1. Missing host desktop VM tooling.
2. Limited host storage.
3. Virtual GPU/DMABUF/compositor/media behavior differs from bare metal.
4. SPICE/RDP/VNC input may not represent direct guest session input.
5. Remote desktop and clipboard/file-sharing privacy risks.
6. Snapshot chains and guest updates can change reproducibility.
7. Public sites are mutable and non-reproducible.
8. Wayland window identity/focus APIs or policies may vary.
9. VM benchmark cannot be combined with host benchmark.
10. KVM nested virtualization/CPU features may differ.
11. 15 GiB host RAM leaves limited overhead for 6-8 GiB guest.

## 9. Resource and provisioning gates

Provisioning may start only after:

- owner approves VM architecture and resource allocation;
- host free storage is confirmed or VM storage moved to sufficient space;
- guest distribution/release is frozen;
- desktop/Wayland/X11 session is verified;
- remote display/input method is selected and privacy-reviewed;
- shared-folder policy is approved;
- snapshot/cleanup procedure is rehearsed.

The owner must explicitly approve provisioning. No VM work is authorized
by this evaluation.

## 10. Proposed VM architecture

```text
Host
├─ KVM/QEMU/libvirt (provisioning pending)
├─ QEMU VM:
│  ├─ KDE Plasma desktop guest
│  ├─ Wayland and, if available, genuine X11
│  ├─ 4 vCPU / 6 GiB RAM
│  ├─ fixed 1920x1080 display
│  ├─ virt display/GPU (to be selected)
│  ├─ sparse system qcow2 (40 GiB allocated max)
│  └─ optional QA disk 10-20 GiB
├─ console: SPICE/approved remote method
├─ SSH: logs/process checks
└─ isolated/shared test fixture transport
```

## Final decision

**REVISE**

- VM approach is the preferred dedicated QA candidate.
- Design needs explicit owner approval and resource/storage validation.
- Do not provision now.
- Existing KDE Wayland remains a secondary bare-metal option.
- Native X11 remains BLOCKED.
- VM evaluation does not authorize lifecycle or compatibility execution.
