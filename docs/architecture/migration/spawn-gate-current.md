# Spawn gate: current state and the boundary failures

The gate, the image ceiling, the development attestation path and the measured-boot verdict as they are today, and where they break the boundary.

## Current state

### The gate

`spawn_verified_as` ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:38-80`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L38-L80 "spawn_verified_as")) runs, in ring 0, for every capsule:

| Step | Where | What it decides |
|---|---|---|
| Built at all | [`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:76-79`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L76-L79 "FeatureDisabled") | An image with no ELF, certificate and manifest is `FeatureDisabled` |
| Boot profile | [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-40`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L40 "check") | Air-gapped, safe and recovery profiles refuse named capsules |
| Identity certificate | [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:40-43`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L40-L43 "NONOS_PRODUCTION_POLICY") | Signed by the baked trust anchor under `NONOS_PRODUCTION_POLICY`; carries the publisher ceiling |
| Measurement | [`src/security/nonos_id_cert/policy.rs:28`](../../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY") | `D_file`, BLAKE3 of the ELF |
| Manifest | [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:56-67`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L56-L67 "verify_with_publisher_measured") | Publisher signature, payload hash equal to `D_file`, target triple, required and optional capabilities within the ceiling of the certificate ([`src/security/capsule_manifest/verify/caps.rs:25-33`](../../../src/security/capsule_manifest/verify/caps.rs#L25-L33 "check_ceiling")), the requested set within the manifest ([`src/security/capsule_manifest/verify/caps.rs:35-43`](../../../src/security/capsule_manifest/verify/caps.rs#L35-L43 "check_grant")), declared endpoints |
| Image ceiling | [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:71-75`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L71-L75 "image_ceiling::gate") | Installed capabilities `& !ceiling` must be zero |
| Tier | [`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:22-28`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L22-L28 "classify") | Namespace `systems.nonos` or under it is Enrolled, anything else Publisher; a Publisher capsule may not take a system or reserved name (`src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs:35-39`) |
| Attestation | [`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26-64`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26-L64 "attest_gate") | The v5 path, bound to its slot and folded natively over `(D_file, required_caps, epoch)`, vendor root first, then enrolled roots ([`src/security/capsule_attest/verify.rs:39-85`](../../../src/security/capsule_attest/verify.rs#L39-L85 "verify_measured")); under an enrolled root a locally built capsule carries a keyed tag in its place; under `nonos-dev-attest`, also a v4 trailer, path and STARK (`src/security/capsule_attest/path.rs:86-109`). Accepted results are cached ([`src/security/capsule_attest/path.rs:48-63`](../../../src/security/capsule_attest/path.rs#L48-L63 "verify_against")) |
| Record | [`src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs:48-63`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L48-L63 "record_attested") | Measurement, capabilities and authority into the attestation registry; PCR 14 extended ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:49`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L49 "capsule_measure::admit")) |

The attestation statement covers the manifest required capabilities, passed at `src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:81`. Optional capabilities the spawn site requests are bounded by the manifest and the ceiling of the certificate and are not part of the proof; [`docs/kernel/processes-and-spawn-gate.md:29`](../../kernel/processes-and-spawn-gate.md#L29 "measure") says so.

### The image ceiling

`ceiling` reads eight bytes staged by the build; a file of the wrong length or a zero value reads back as every capability ([`src/security/image_ceiling/value.rs:42-53`](../../../src/security/image_ceiling/value.rs#L42-L53 "ceiling")). The build copies `nonos-data/trust/policy/image_capability_ceiling.bin`, or writes eight zero bytes when it is absent (`build_trust_stage.rs:29-36`). The committed file holds `0x1fdfffff7d` at `551bbd34`, which refuses bits 40 to 43 that four capsules declare and admits bit 9 that none declares (NKA-2026-023). `scripts/check_image_ceiling.py` detects the disagreement ([`scripts/check_image_ceiling.py:38-47`](../../../scripts/check_image_ceiling.py#L38-L47 "ceiling")). At `551bbd34` it runs in the make static lane ([`nonos-ci/run-static-checks.sh:5477-5485`](../../../nonos-ci/run-static-checks.sh#L5477-L5485 "ceiling"), reached from `nonos-mk-static` at [`mk/40-boot-verify.mk:24`](../../../mk/40-boot-verify.mk#L24 "nonos-mk-static")), but a baseline accepts both known problems until the next seal (`scripts/baselines/image-ceiling.txt`, read from [`scripts/check_image_ceiling.py:38`](../../../scripts/check_image_ceiling.py#L38 "ceiling")), so it passes; no GitHub workflow runs it. The finding of the audit that it was wired into no build is true of the commit of the audit. The nix build computes its own ceiling per profile from the catalogue ([`tools/nix/image.nix:78-83`](../../../tools/nix/image.nix#L78-L83 "ceiling")).

### The development attestation path

[`src/lib.rs:41-45`](../../../src/lib.rs#L41-L45 "profile_guards") refuses `nonos-dev-attest` only beside `nonos-release`. `nonos-production` does not imply `nonos-release`, so the combination compiles and admits path-only trailers, while three comments say it is refused (`Cargo.toml:343`, `src/security/capsule_attest/path.rs:86-92`; NKA-2026-026).

### The measured-boot verdict

`check_bootloader` decides once whether the loader that ran is the enrolled one ([`src/security/boot/loader_check/run.rs:28-55`](../../../src/security/boot/loader_check/run.rs#L28-L55 "check_bootloader")). With a TCG log, PCR 4 and the rollback floor it calls `nonos_boot_measure::gate::measured`, whose replay keeps only the last `EV_EFI_BOOT_SERVICES_APPLICATION` digest ([`nonos-boot-measure/src/tcg/replay.rs:59-60`](../../../nonos-boot-measure/src/tcg/replay.rs#L59-L60 "EV_EFI_BOOT_SERVICES_APPLICATION")) and treats it as the loader ([`nonos-boot-measure/src/gate/verdict.rs:49-70`](../../../nonos-boot-measure/src/gate/verdict.rs#L49-L70 "measured")). A foreign application that loads the genuine loader without starting it is admitted as `Measured` (NKA-2026-012). A `Refused` or `NoEvidence` verdict halts the boot ([`src/kernel_core/init/entry/loader_refusal.rs:44-55`](../../../src/kernel_core/init/entry/loader_refusal.rs#L44-L55 "NoEvidence")).

## The boundary failures

- **NKA-2026-023**: the one bound the kernel enforces on every capsule fails open when its input is wrong.
- **NKA-2026-026**: what ring 0 admits depends on a compile-time combination, and the guard against the dangerous combination is incomplete.
- **NKA-2026-012**: a verdict is computed from evidence that does not support it. Where it runs does not matter to the bug.

Together they show the two jobs of the spawn gate mixed in ring 0: the **bound** (how much authority any capsule may ever hold), which must be that of the kernel, and the **decision** (whether this capsule is the one its signatures and proof say), which need not be.
