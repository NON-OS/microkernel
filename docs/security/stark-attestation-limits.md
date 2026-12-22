# STARK attestation: limits, tests and the loader gate

This page covers what a trailer does not prove, development images, the tests, and the `kernel_verify` gate of the loader.

## What a trailer does not prove

- That the image is signed. Signatures are a separate check, on [Boot chain and signatures](boot-chain-and-signatures.md).
- What a capsule may do beyond the capability word bound into its context, or that its code behaves.
- Anything about a root the gate did not supply. The root is always the compiled-in of the gate or signed value.
- Which slot it is. The v3 path sits in the v4 trailer beside the proof, in the clear, so anyone holding a trailer learns the slot position and siblings.
- Freshness by epoch. `POLICY_EPOCH` and `BOOT_EPOCH` are both 1 ([`src/security/capsule_attest/layout.rs:20-21`](../../src/security/capsule_attest/layout.rs#L20-L21 "POLICY_EPOCH"), [`nonos-boot-measure/src/gate/membership.rs:28-29`](../../nonos-boot-measure/src/gate/membership.rs#L28-L29 "BOOT_EPOCH")); a new root at each enrollment does that work. See [Rollback protection](rollback-protection.md).

The path check rests on the collision resistance of Poseidon, and the soundness of the proof is the claim of the STARKs repository. No proof in this tree covers either.

## Development images

A [development image](../overview/glossary-claim-epoch.md#development-image) takes, for its kernel and loader, trailers that are the v1 path alone; its capsules carry v5 trailers as a release does, and it also takes a v4 capsule trailer from a tree enrolled before v5. The flake adds the kernel feature `nonos-dev-attest` to a profile with `dev` set, gives that profile the `dev-qemu` loader, and refuses `nonos-dev-attest` with any other loader ([`tools/nix/config.nix:142-168`](../../tools/nix/config.nix#L142-L168 "qemu")). The kernel refuses to compile it beside `nonos-release` with a `compile_error` (`src/profile_guards.rs`). Its capsule gate checks such a v4 trailer in `dev_v4`, path and STARK ([`src/security/capsule_attest/path.rs:94-109`](../../src/security/capsule_attest/path.rs#L94-L109 "dev_v4")). The seal sets `NONOS_ENROLL_PATHS` for such an image and refuses to seal it as a release ([`tools/nonos_seal/__main__.py:50-61`](../../tools/nonos_seal/__main__.py#L50-L61 "NONOS_ENROLL_PATHS")).

## Tests

- `proofs-nonos-attest-path`: 43 host tests of the path crate, known answers, tamper and hostile input. Passed in this release flake checks.
- `attest-poc`: the kernel self-attestation path on the host, enrolled, embedded with the real footer assembler, parsed and checked, and the attacks on each; it covers the path half only. Passed.
- `attest-battery`: the red-team battery and parser fuzz in `security/nonos-secops`, also the path half only; the STARK half is held by the `selftest` of the enroll tool ([`security/README.md:8-13`](../../security/README.md#L8-L13 "selftest")). Passed.
- `proofs-stark_proofs`: host tests of the in-tree `userland/stark_proofs` crate, which tests the v3-era engine, not `nox_verify` and not the STARKs prover that shares its name. On 2026-12-21 host `cargo test` passed 207 and ignored 16.
- `proofs-nonos-stark-enroll` runs the STARK half of a gate over a real proof: it proves one format 8 kernel slot and checks that `nox_verify`, through `nonos-proof-verify`, accepts it and refuses a flipped proof byte, a public word that was not proved and a proof naming another format ([`nonos-stark-enroll/src/stark_refusal_tests.rs:64`](../../nonos-stark-enroll/src/stark_refusal_tests.rs#L64 "a_real_kernel_proof_is_format_8_and_accepted")). The `selftest` does too (`selftest`, [`nonos-stark-enroll/src/main.rs:40`](../../nonos-stark-enroll/src/main.rs#L40 "selftest")), and so does check D of the seal on every trailer it writes.
- The booted refusal test boots a test kernel under QEMU and expects four refusals (`flip`, `extra_cap`, `kernel_kind`, `stale_epoch`) and one admission (`CASES`, [`nonos-ci/attest_refusal_check.py:26`](../../nonos-ci/attest_refusal_check.py#L26 "CASES")). It is the make target `nonos-mk-attest-refusal-run` (`ATTEST_REFUSAL_LOG`, [`mk/25-attest-refusal.mk:83-88`](../../mk/25-attest-refusal.mk#L83-L88 "ATTEST_REFUSAL_LOG")), and was not run for this release.
- Two Kani harnesses for `parse_v4` and the v3 reader live in `nonos-attest-path/src/kani_proofs.rs`; `Kani` runs in its own workflow, outside the flake checks (`tools/nix/checks.nix:5-7`), and was not run for this release.

## The loader kernel_verify gate

### Kernel self-attestation (`nonos-bootloader/src/kernel_verify/self_attest.rs`)

Kernel self-attestation is checked before the jump. A v4 trailer: the path is folded from this kernel leaf to the enrolled root, then the STARK proof of the same slot is checked over words built from the kernel bytes alone.

The enrolled kernel measurement root the boot chain trusts is provisioned by `build.rs` from `NONOS_KERNEL_ATTEST_ROOT`. Only a dev build may carry it zeroed, which accepts nothing. It is a static read through black_box, so it stays 32 contiguous bytes in the image where the build receipt finds it. `enrolled_root` is the root the gate folds to, for the handoff.

`verify_kernel_self_attestation` is true only when the path folds from exactly this kernel leaf to exactly this root and the STARK proof of that slot verifies.

The trailer of a development kernel is the path alone. The context is built from this kernel bytes as above and the path must fold to the same enrolled root; only the STARK proof is absent. `verify_kernel_path_only` is built only with dev-attest, which only the development loader policy turns on.

`proof_len` is the STARK proof length in a v4 kernel trailer, zero for any other bytes.

### The self-attestation trailer check (`nonos-bootloader/src/kernel_verify/trailer.rs`)

The kernel self-attestation trailer is carried in the image proof footer. `verify_kernel_self_attestation` checks that path trailer against the enrolled boot root. Without a valid one the gate refuses the kernel in every mode, development included. What was found is recorded as well as the verdict, so the boot screen can say which of the two it was.

### The attestation policy (`nonos-bootloader/src/kernel_verify/policy.rs`)

`attest_policy` reports what the kernel is told it was checked against. Everything is zero unless the path gate passed, so a dev boot that skipped it reports no root rather than one it never met. `kernel_attested` is whether the kernel measurement is enrolled under the boot root.

### The verify result (`nonos-bootloader/src/kernel_verify/types.rs`)

In `CryptoVerifyResult`: `path_attested` is the kernel self-attestation path verified against the enrolled root. `proof_present` is whether the proof footer of the image carried a self-attestation trailer. `proof_len` is that the STARK proof of the trailer in bytes, zero unless it reads as a v4 kernel trailer.
