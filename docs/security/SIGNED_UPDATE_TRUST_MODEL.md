# D-06 — Signed Update Trust Model

Status: design only; no updater implementation authorized.

## Trust boundaries

- Release operator signs a release manifest/artifact.
- Distribution host transports artifacts; compromise must not become
  equivalent to signing authority.
- Client verifies signatures and policy before replacing the active app.
- OS/package manager/Flatpak/AppImage supply-chain boundaries must be
  modeled; this design covers application updates and must not claim
  to secure OS package trust.
- User is the final authority for channel/installation consent.

## Signing authority

Use one dedicated release-signing key for v1, ideally held in an
HSM/offline signing system, rather than developer laptops or CI secrets.
If a threshold ceremony is adopted, identify M-of-N custodians and
attestation requirements before implementation. CI should request a
signed artifact from a controlled release signer, not hold the private key.

## Key custody

- Private key material never enters source, logs, chat, or normal
  developer secrets.
- Offline root/long-lived trust key; optional online release key with
  shorter rotation if justified.
- Separation of duties: build, review/approval, signing, and publication.
- Backup is encrypted, geographically separated, access-controlled, and
  tested via recovery drill.
- Audit custody/ceremony and retain signed (non-secret) records.

## Public key distribution

- Embed initial public key and/or trust anchor in the shipped app.
- Deliver subsequent trust-anchor updates only through an authenticated
  dual-control release process or OS package trust; never via the same
  unauthenticated channel as the update artifact.
- Publish fingerprints through independently maintained channels and
  packaging metadata.
- Pin key IDs and algorithms; ambiguity must fail closed.

## Package verification

Client should verify, before activation:

1. expected channel/platform/architecture/package format;
2. signed manifest and artifact digest;
3. public-key/signature validity and authorized key identifier;
4. package structure and size/resource policy;
5. installer signatures/checksums required by the target format.

No “valid digest” or “valid signature” result should be shown without
also binding digest/signature to the exact artifact.

## Version validation

- Parse versions with a strict, specified format.
- Reject downgrade unless explicitly authorized for a documented recovery
  or first-install scenario.
- Reject equal build from the wrong channel, malformed, or ambiguous
  versions.
- Bind release notes/manifest ID to artifact digest.

## Rollback protection

- Maintain minimum accepted version and/or monotonic release counter;
  counters themselves require signed manifest protection.
- Preserve prior signed package and a tested rollback path.
- Failed signature/digest/installer validation keeps active version
  running and reports no success.
- Do not automatically roll back to an unsigned or newly signed
  untrusted build.

## Failed update recovery

- Staging/atomic replacement; never overwrite the active executable until
  validation and preflight complete.
- Preserve previous package/configuration; quarantine partial downloads.
- Installer failure retains active version and allows manual retry or
  user-directed rollback.
- Recovery UI must not expose credential or browsing data.

## Key rotation

Publish overlap manifests signed by old and new authorized keys for a
bounded, documented period. Embed the new trust anchor through a
verified release and define when old-key trust expires. Verify downgrade
and freshness policy across rotations.

## Compromised signing key

1. Stop signing and publication; revoke/distribute trust emergency notice.
2. Preserve evidence and identify affected manifest ranges/builds.
3. Publish signed compromise notice from an independent root/channel.
4. Add compromised key/version constraints to clients and distribution.
5. Activate recovery key per rehearsed incident procedure.
6. Notify affected users/packages and publish remediation timeline.

Compromise response must not depend solely on the compromised release
channel.

## Open decisions requiring owner approval

- Key algorithm and offline/HSM custody.
- M-of-N threshold ceremony.
- Channels and minimum-version policy.
- Embedded trust-anchor update mechanism.
- OS/AppImage/Flatpak installer-specific verification.
- Incident and revocation authority.
