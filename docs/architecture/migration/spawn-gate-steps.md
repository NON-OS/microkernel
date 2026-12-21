# Spawn gate: migration steps and risks

The order of the move, which in-place fixes still matter, and what can go wrong.

## Migration steps

1. **Make the ceiling fail closed.** Generate `image_capability_ceiling.bin` in `build.rs` from the catalogue for the profile being built (the computation [`tools/nix/image.nix:88-89`](../../../tools/nix/image.nix#L88-L89 "ceilingOf") already does), empty its baseline once the committed file is regenerated, run `scripts/check_image_ceiling.py` in a CI workflow as a blocking job, and make `ceiling()` a compile error, not `UNRESTRICTED`, for a missing or zero value when `nonos-production` or `nonos-release` is set.
   *Invariant*: the ceiling equals the union of the shipped capsules' declared ceilings, in every build path. *Test*: the check script exits 0; a build with the file removed fails.
2. **Close the development-attestation guard.** Refuse `nonos-dev-attest` beside `nonos-production` at compile time, unless an explicit development marker feature is also set; correct the three comments.
   *Invariant*: a production build admits no path-only trailer. *Test*: `cargo check` with `nonos-production,nonos-dev-attest` fails.
3. **Fix the boot verdict.** Apply the nsh PCR 4 rule in `nonos-boot-measure` replay and verdict.
   *Invariant*: a boot where a foreign application ran before the enrolled loader is not `Measured`. *Test*: the audit gate-level reproduction as a regression test.
4. **Extract the verification code into a `no_std` crate** (`nonos_admit`): certificate, manifest, attestation, admission cache, dev and local roots, tier and reserved names. The kernel gate calls it; nothing else changes.
   *Invariant*: the gate admits and refuses exactly the same images. *Test*: run the crate host tests over every capsule artefact in `nonos-data/trust/capsules`; boot.
5. **Ship the verifier capsule** with the IPC of today, serving the `VerifyRequest` set from `nonos_admit`. Move the userland callers of `MkCapsuleVerify`, `MkLocalVerify` and `MkLocalSign` (the installer, `userland/capsule_installer/src/server/handlers/pkg_verify.rs`, and the personality, `userland/capsule_linux/src/linux/attest_publisher.rs`, `userland/capsule_linux/src/linux/attest_local.rs`) to it. The kernel calls stay for one release.
   *Invariant*: every userland verification answer equals those of the kernel. *Test*: run both on every request in a test build and compare.
6. **Introduce verdicts with an interim kernel table.** A kernel table of single-use verdicts, written by `MkVerdictCreate` from the process whose measurement equals the pinned verifier digest. `spawn_verified_as` and `MkCapsuleLoad` accept a verdict in place of running `preflight`; they still apply the ceiling and record the measurement.
   *Invariant*: no capsule receives a capability bit outside the ceiling; the recorded measurement of every capsule is the digest of the bytes the kernel loaded. *Test*: a test verifier with a different digest is refused verdict authority; a verdict for image A presented to spawn image B is refused.
7. **Move every spawn onto verdicts and delete the kernel verification.** Remove `src/security/{capsule_manifest,nonos_id_cert,nonos_trust_anchor,capsule_attest,admission_cache,dev_roots,local_build,attest_policy}` and the verification crypto from ring 0; delete `MkCapsuleVerify`, `MkLocalVerify`, `MkLocalSign` and the root-enrolment calls; delete `nonos-dev-attest` from the kernel features (it becomes a feature of the verifier build, and a release kernel pinned table never names a development verifier).
   *Invariant*: as step 6. *Test*: boot every profile; compare the attestation registry with step 6.
8. **Class masks.** With the object model, the ceiling check moves from [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:71-75`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L71-L75 "image_ceiling::gate") to capability transfer, where it binds every path, including grants (`MkCapGrant` today bounds grants by the envelope, [`src/syscall/microkernel/capability/handlers.rs:36-57`](../../../src/syscall/microkernel/capability/handlers.rs#L36-L57 "sys_cap_grant"), which `src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:77` derives from the ceiling).
   *Invariant*: no process ever holds a class outside the ceiling. *Test*: a capsule asking a granting service for a capability of a class outside its mask receives `EPERM` from the kernel at transfer.

## Do the in-place fixes stay necessary?

| Fix | After the migration |
|---|---|
| NKA-2026-023: generated, checked, fail-closed ceiling | Necessary, and more important: the ceiling is the one bound left in ring 0 |
| NKA-2026-026: compile guard | Necessary until step 7, then the feature leaves the kernel |
| NKA-2026-012: nsh PCR 4 rule | Necessary; the code moves to the attest service unchanged |

## Risks

- **Bootstrapping order.** Until init runs in ring 3, the verifier is spawned by the ring-0 gate like any capsule, verified by the copy of the kernel itself of `nonos_admit`, and then pinned. The pinned digest must be the one the build produced for the same image the trust set signs; the build must compute both in one step.
- **Verdict confusion.** A verdict names `D_load`; the kernel compares it at start. A verifier bug that computes `D_load` wrongly refuses good images, which fails closed.
- **Optional capabilities remain unproved.** The verdict carries `proved_classes` separately so the attestation document can show which classes a proof covers. Whether optional capabilities should be proved is an open question ([14-open-questions.md](../14-open-questions.md)).
- **Locally built capsules.** Their keyed tag uses a key the kernel derives from the TPM (`src/security/local_build/identity.rs:45`). In the target the verifier asks tpm for an HMAC under a label bound to the verifier measured digest, so only the pinned verifier can mint or check such tags.
