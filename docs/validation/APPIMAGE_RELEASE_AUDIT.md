# AppImage Release Audit — v0.1.3

## Artifact

- Name: `Magnoa_0.1.1_amd64.AppImage`
- Size: 105.69 MiB
- SHA-256:
  `638ae87277dcd471f5812c56057899f72c5e94ebbf2b037f2dac3f1a015113d3`
- Format: ELF 64-bit x86-64, static-pie, stripped, from AppImage extract

## Integrity

The file is readable and `file` identifies an ELF/AppImage payload.
A reproducibility comparison against a separately built artifact was not
performed in this milestone. No signature verification is available:
the product signed-update trust model is design-only.

## Launch

Smoke launch succeeded with
`WEBKIT_DISABLE_DMABUF_RENDERER=1` and `--appimage-extract-and-run`.
Logs showed:

- Magnoa v0.1.1 start;
- session snapshot restored 1 tab;
- content webview creation;
- HTTPS navigation;
- page load Finished.

The DMABUF workaround is environmental; plain-launch behavior on all
hardware and distributions is not established.

## Runtime dependencies

Extracted `ldd` resolved bundled AppDir copies or system copies of:

- GTK 3 / GDK / Cairo;
- WebKitGTK 4.1;
- JavaScriptCoreGTK 4.1;
- libsoup 3;
- GLib/GIO/DBus;
- Wayland/X11-related libraries.

This is an inventory, not a portability certification.

## Profile isolation

The benchmark uses throwaway profiles and `MAGNOA_PROFILE_DIR`.
Fresh interactive profile-isolation forensics were not performed.

## Logging

Smoke logs contain process/navigation/page-load events and hostnames;
logs should be reviewed against the redaction policy before sharing.

## Permissions/download/privacy

No fresh interactive permission prompt/download/private-tab audit was
performed in this milestone. Prior unit/code evidence is not a substitute.

## License, SBOM, notices

- License file exists.
- `docs/release/SBOM.cdx.json` exists.
- `docs/release/THIRD-PARTY-NOTICES.md` exists.
Completeness, target-graph accuracy, and release-time regeneration need
release-owner verification.

## Signed updates

No updater/signature verification is implemented or claimed.
