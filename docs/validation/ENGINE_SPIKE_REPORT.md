# Engine Architecture Spike Report — v0.1.2

## Scope

Compare:

A. Tauri 2 + Wry + WebKitGTK (current) with targeted raw integration.
B. CEF-based architecture.

No production migration is proposed or performed. A CEF POC is not
necessary for capabilities already verified or clearly constrained by
the APIs; uncertain CEF/Linux packaging details require owner-selected
validation if CEF becomes a candidate.

## Decision problem

Can Magnoa obtain missing browser controls and sufficient Linux desktop
compatibility while preserving the Rust/Tauri shell and avoiding an
unapproved rewrite?

## Evidence reviewed

- Current runtime: WebKitGTK 2.54.5/4.1, Tauri 2.13.1, Wry 2.14.
- Existing raw-API/source and runtime findings:
  subresource `on_web_resource_request` tauri://-only / public API does
  not expose general Wry subresource interception;
  Tauri multiwebview requires unstable feature;
  download/permission signals are available via Tauri surface;
  DevTools and network/certificate views are limited.
- No CEF binaries or source integration were available in this checkout.
  CEF claims below are architectural expectations requiring POC
  verification, not local runtime evidence.

## Objective comparison

| Area | Tauri/Wry/WebKitGTK (current) | CEF-based |
|---|---|---|
| Subresource interception | Public Tauri/Wry surface insufficient for general request interception; raw WebKit content-filter/request hooks require targeted unsafe/internals/adapter work | Chromium content/browser hooks may support request interception; exact CEF Rust binding/API and site process boundaries need POC |
| Network inspection | Not exposed completely; partial Rust helpers only | Chromium DevTools Protocol/network APIs possible, but integration/masking/IPC cost |
| Cookie/storage | Engine contexts/data dirs; app-level controls partial | CEF CookieManager/storage APIs; access and private contexts need POC |
| Private isolation | Incognito-ish content contexts; forensics incomplete | Off-the-record contexts possible; disk/process isolation and deletion semantics need POC |
| Multi-tab | Tauri child webviews; unstable API, shell/content context shape | Browser/OSR architecture can be more explicit; substantial shell refactor |
| Multi-process | WebKit process model | Chromium multi-process model mature |
| Developer tools | Debug-only Tauri DevTools; network/cert not exposed | Strong DevTools/CDP potential |
| Certificate | OS/engine handling; app certificate view absent | CEF/Chromium cert APIs/DevTools potential; exact Rust surface POC |
| Memory | 360/533/717 MB PSS for 1/5/10 measured tabs (trivial local page) | Likely substantial shell/runtime and renderer process overhead; unsupported to claim a number |
| Startup | 0.386 s local-page Wayland smoke baseline | Not measured; likely varies packaging/runtime |
| Security | WebKit sandbox/platform caveats; Rust IPC allowlist | Chromium sandbox/update model; embedding and subprocess attack surface |
| Linux | Proven in KDE Wayland (current); GTK/DMABUF caveats | Supported distribution/dependency matrix varies |
| Windows/macOS | Not implemented | CEF cross-platform but packaging/signing/updates substantial |
| Packaging | AppImage proven locally; Flatpak/GTK runtime unresolved | Larger dependency and redistributable runtime |
| License | Tauri/Wry/WebKit/license stack | CEF BSD plus Chromium/third-party obligations |
| Maintenance | Tauri/Wry unstable API/API drift for multiwebview | CEF ABI, Chromium tracking and security update cadence |
| Rust integration | Native composition | C bindings or Rust wrapper/adapters; subprocess/native window complexity |

## Trade-offs

Current approach can evolve incrementally but is constrained by public
Tauri/Wry APIs and unstable multiwebview. Raw WebKit integration may
unlock subresource and process controls but increases upstream coupling,
unsafe/native maintenance, and GTK3/4 migration risk.

CEF offers stronger Chromium capabilities and DevTools/process
architecture, but it is not a drop-in adapter. It can require a large
browser-shell rewrite, native-child-window/OffscreenRendering decisions,
CEF subprocess packaging, cross-platform lifecycle work, and substantially
larger binary/runtime footprint.

## Migration cost

- Targeted WebKit raw adapter: medium for a narrow spike; high for
  complete browser control; production-risk and API maintenance unknown.
- CEF: high to very high migration; native integration, event/IPC mapping,
  tab/process model, packaging, security, and testing must be rebuilt or
  substantially adapted. Platform certification and license review required.

## Recommendation

Retain Tauri/Wry/WebKitGTK for v0.1.2 and do not migrate to CEF. Pursue
targeted raw-engine validation only for a narrowly stated capability
where API uncertainty is blocking. CEF should become a formal option
only after the compatibility gate and owner approval, with a small
Linux POC covering request interception, private contexts, cookies,
tabs/processes, DevTools, certificate data, and AppImage/Flatpak
constraints.

## Unresolved questions

- Which missing capability is the actual compatibility/security blocker?
- Is targeted raw WebKit integration acceptable from safety/maintenance?
- Which 20-site/capability gate is ratified?
- Is CEF licensing/distribution acceptable to the owner?
- What Windows/macOS support is in scope before CEF is selected?

Major migration requires explicit owner approval.
