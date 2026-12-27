# Boot chain and signatures: Secure Boot, capsules and refusals

This page covers Secure Boot, the check the kernel makes of its loader, capsule signatures, what a refusal looks like and the limits of the chain.

## Secure Boot

The make rules leave the loader unsigned for Secure Boot. The seal `secure_boot` signs `BOOTX64.EFI` with the db key through `sbsign` and checks it with `sbverify`, or uses `osslsigncode` on macOS ([`tools/nonos_seal/chain.py:107-118`](../../tools/nonos_seal/chain.py#L107-L118 "osslsigncode")). Without the db key the loader stays unsigned, and a `--release` seal of a `production` loader stops, as `secure_boot` is called with that requirement ([`tools/nonos_seal/__main__.py:116`](../../tools/nonos_seal/__main__.py#L116 "secure_boot")).

The signature lands in the PE certificate table, which the Authenticode digest leaves out, so signing does not change the loader enrolled measurement. At enrollment, `authenticode_of` refuses a loader whose digest would change when a signer pads it to eight bytes ([`nonos-stark-enroll/src/measure.rs:33-46`](../../nonos-stark-enroll/src/measure.rs#L33-L46 "authenticode_of")).

With Secure Boot on, the loader also checks its own Secure Boot chain, and `verify_chain` stops the boot on a failure unless the loader was built with the development policy ([`nonos-bootloader/src/boot/security/policy.rs:46-54`](../../nonos-bootloader/src/boot/security/policy.rs#L46-L54 "verify_chain")). The Hardened entry says it refuses to boot without Secure Boot and a TPM, next to `Hardened` in the menu ([`nonos-bootloader/src/bootmenu/entries.rs:49-54`](../../nonos-bootloader/src/bootmenu/entries.rs#L49-L54 "Hardened")). The TPM half is the [rollback floor](../overview/glossary-peer-list.md#rollback-floor), described on [Rollback protection](rollback-protection.md). The code that enforces the Secure Boot half is in the loader verification module and is not covered here.

Secure Boot decides which loader the firmware starts; it checks neither the kernel nor any capsule. The loader checks the kernel against the keys and the kernel root compiled into that same loader. The kernel checks the loader against the device policy key compiled into that kernel, and each capsule against the trust anchor and the policy root compiled into it. With Secure Boot off, an image sealed whole with other keys therefore passes every check on this page but the Hardened one. What it cannot do is open this machine [data volume](../overview/glossary-claim-epoch.md#data-volume) or anything else sealed under its [machine key](../overview/glossary-linux-personality.md#machine-key): its loader and kernel change PCR 4 and PCR 9, so the TPM gives it another one (`BOUND_PCRS`, [`src/security/tpm/machine_key/pcrs.rs:24-27`](../../src/security/tpm/machine_key/pcrs.rs#L24-L27 "BOUND_PCRS")). Booting with Secure Boot on is not tested in this release.

## The kernel checks its loader

The firmware measures every UEFI application it starts into [PCR](../overview/glossary-linux-personality.md#pcr) 4 and logs it, as the header of `nonos-boot-measure/src/lib.rs` describes. The kernel replays that log, takes the loader measurement from it, and holds it to the boot-root record, which the release signs with the device policy key. `signed` checks that ECDSA P-256 signature against the key compiled into the kernel, and an all-zero key verifies nothing ([`src/security/boot/loader_check/key.rs:27-38`](../../src/security/boot/loader_check/key.rs#L27-L38 "signed")). The steps and verdicts are on [Measured boot and the TPM](measured-boot-and-tpm.md), and the loader STARK slot is on [STARK attestation](stark-attestation.md).

## Capsules

A capsule ships three files beside its ELF: a NONOS ID certificate signed by the trust anchor, a [capsule manifest](../overview/glossary-linux-personality.md#capsule-manifest) signed by its publisher, and its attestation trailer, each named after `CAPSULE_BIN_NAME` ([`nonos-mk/capsule.mk:101-103`](../../nonos-mk/capsule.mk#L101-L103 "CAPSULE_BIN_NAME")).

The certificate `verify` refuses a certificate whose trust-anchor epoch is below the epoch of the policy (`EpochStale`), whose serial or NONOS id is revoked, or which is outside its validity window when the caller passes a time ([`src/security/nonos_id_cert/verify/checks.rs:32-49`](../../src/security/nonos_id_cert/verify/checks.rs#L32-L49 "EpochStale")). For each required algorithm the certificate must then carry a trust-anchor signature, or the result is `TrustAnchorPolicy`, and that signature must verify under a policy key of the same algorithm, or the result is `TrustAnchorBadSig`; a policy key outside its own validity window is skipped when the caller passes a time ([`src/security/nonos_id_cert/verify/dispatch.rs:48-49`](../../src/security/nonos_id_cert/verify/dispatch.rs#L48-L49 "TrustAnchorBadSig")).

`verify_with_publisher_measured` checks the manifest in this order ([`src/security/capsule_manifest/verify/publisher.rs:32-58`](../../src/security/capsule_manifest/verify/publisher.rs#L32-L58 "verify_with_publisher_measured")):

| Check | Refusal |
|---|---|
| BLAKE3 of the certificate file equals the manifest certificate id | `NonosIdCertIdMismatch` |
| the namespace matches one of the certificate globs | `NamespaceOutsideCert` |
| required and optional capabilities sit inside the ceiling of the certificate | `CapsExceedCeiling` |
| one valid publisher signature per required algorithm, from a key in the certificate, not revoked | `PublisherBadSig`, `PublisherKeyRevoked`, `PublisherPolicy` |
| BLAKE3 of the ELF equals the manifest payload hash | `PayloadHashMismatch` |
| the target triple matches the spawn site | `TargetTripleMismatch` |
| every endpoint the spawn site registers is declared | `EndpointDeclDrift` |
| the grant sits inside required and optional | `GrantOutsideManifest` |

The STARK check that follows is on [STARK attestation](stark-attestation.md). The wire formats of the certificate and the manifest are on [Signing and publisher keys](../userland/signing-and-publisher-keys.md).

At build time `capsule-sign sign-id-cert` signs each certificate with the two trust-anchor seeds (`NONOS_TA_ED25519_SEED`, [`nonos-mk/capsule.mk:262-281`](../../nonos-mk/capsule.mk#L262-L281 "CAPSULE_SIGN_BIN")). `capsule-sign sign-manifest` then signs the manifest with the publisher two seeds, and `verify-manifest` checks it at once (`CAPSULE_SIGN_BIN`, [`nonos-mk/capsule.mk:269-291`](../../nonos-mk/capsule.mk#L269-L291 "CAPSULE_SIGN_BIN")). With `NONOS_TRUST_REUSE` set to 1 nothing is signed: the committed certificate and manifest must exist, and `verify-manifest` checks them and the freshly built ELF against the enrolled payload hash, unless `NONOS_ENROLL_BUILD` is also 1, which only requires that they exist ([`nonos-mk/capsule.mk:285-313`](../../nonos-mk/capsule.mk#L285-L313 "NONOS_ENROLL_BUILD")).

## What a refusal looks like

| Where | What failed | What you see |
|---|---|---|
| Loader | no signature, in any mode but Development | `Kernel not signed` on screen, then `[FATAL] kernel not signed` and a warm reset |
| Loader | invalid signature | `Signature invalid`, then `[FATAL] kernel signature invalid` |
| Loader | a signed kernel whose trailer does not verify, in any mode | `Kernel self-attestation invalid`, then `[FATAL] kernel self-attestation invalid` |
| Loader | rollback index below the TPM floor | `Rollback: tpm floor N above image index M`, then `[FATAL] rollback index below TPM floor` |
| Loader | Hardened or Air-Gapped, and no floor could be read | `TPM rollback floor missing` and why, on screen and after `[FATAL]` |
| Loader | Any signed mode but Recovery, and the TPM record is of another system or release key, or cannot be read | `TPM rollback record of another system or release key` or `TPM rollback record unreadable` |
| Loader | Any signed mode but Recovery with a floor shadow, and Hardened or Air-Gapped always, when the TPM does not answer | `TPM does not answer` |
| Loader | Any signed mode, and the base of the TPM record was deleted or put back empty | `TPM rollback record deleted`, and `; the one on the disk remains` when there is one |
| Loader | in Development, a kernel that is not enrolled | `kernel attestation required`, then `[FATAL] kernel self-attestation missing` |
| Kernel | the loader failed the check of the kernel | the notice `The bootloader failed the kernel check`; no program starts |
| Kernel | no boot-root record or no loader trailer | the notice `The bootloader could not be checked`; no program starts |
| Kernel | a capsule trailer is refused | `[ZK-ATTEST] FAIL` with the capsule name and reason on the serial line; that spawn fails |

The loader messages come from `handle_no_signature` and its neighbours ([`nonos-bootloader/src/boot/crypto/signature/error.rs:27-74`](../../nonos-bootloader/src/boot/crypto/signature/error.rs#L27-L74 "handle_no_signature")) and from `enforce_floor` ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-62`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L30-L62 "enforce_floor")). The on-screen lines appear only when the loader has a graphics console; the `[FATAL]` line and the warm reset happen either way. `attest_kernel` gives the Development line ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34-54`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34-L54 "attest_kernel")). The kernel come from `refuse_unchecked_loader` ([`src/kernel_core/init/entry/loader_refusal.rs:34-55`](../../src/kernel_core/init/entry/loader_refusal.rs#L34-L55 "refuse_unchecked_loader")) and `attest_gate` ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26-64`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26-L64 "attest_gate")).

## Limits

- The loader verification module (the signature checks, the key-id comparison, the footer validation, the Secure Boot chain check, and the TPM extend and NV code) is not described in these pages. The order of its checks and its internal refusal reasons are not stated here.
- In the make flow, a loader built with `NONOS_TRUST_ANCHOR_PUBKEY` compiles in the Ed25519 key that file holds, while `sign-kernel` signs with `SIGNING_KEY`; a kernel signature can only verify under the compiled-in key when the two are one key pair ([`mk/20-build.mk:137-152`](../../mk/20-build.mk#L137-L152 "SIGNING_KEY")). The flake sets that variable to the public half of the kernel signing key (`NONOS_TRUST_ANCHOR_PUBKEY`, [`tools/nix/image.nix:188-190`](../../tools/nix/image.nix#L188-L190 "kernelObjectSource")).
- `mk-trust-policy` always writes empty revocation lists and zero flags, though the kernel reads all three lists, as `TrustAnchorPolicyInput` shows ([`nonos-sign/src/cli/trust_policy/run.rs:47-54`](../../nonos-sign/src/cli/trust_policy/run.rs#L47-L54 "TrustAnchorPolicyInput")).
- Revocation is baked, not live: the three lists the kernel reads (certificate serials, NONOS ids, publisher key ids) are in the trust-anchor policy compiled into the kernel image, and nothing loads a list at run time, so a capsule is revoked by shipping a new kernel whose policy names it, under the rollback protection of the image. A serial revokes only the certificates issued with it: `sign-id-cert` takes the serial from its caller and defaults it to 0, so revoking one capsule by serial needs its certificate issued with a serial of its own, and a revocation by NONOS id is the narrower one meanwhile (NKA-2026-028).
- Capsules spawned from the kernel image at boot pass no time, so certificate validity windows are not checked for them, as in `spawn_verified` for the VFS capsule ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:27`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L27 "spawn_verified")). A capsule loaded from the store passes the wall clock once it is set, through `validity_now_ms` ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs:43`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs#L43 "validity_now_ms"), [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs:27`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs#L27 "validity_now_ms")).
- `verify_kernel_self_attestation` in the kernel has no caller; it is kept as a copy of the loader check ([`src/security/kernel_attest.rs:39-53`](../../src/security/kernel_attest.rs#L39-L53 "verify_kernel_self_attestation")).
