# Kernel attestation profile v2: the move, what it touches, open questions

This page covers the order in which the gates move to v2, the code and proofs the move touches, and what is still open.

## Moving the gates: two verifiers, then one

v4 already refuses any proof whose 32-byte parameter identity its statement
does not accept (`nox_verify/src/statements.rs`). The transition uses that:

1. **Both accepted.** The attestation statement accepts the v1 identity and
   the v2 identity. Enrolment (`nonos-stark-enroll`) emits v2 trailers. A
   gate verifies whichever identity a trailer carries; v1 trailers already in
   images keep verifying.
2. **v2 preferred.** The release reseals every image and capsule with v2
   trailers and checks, with `nonos-proof-verify`, that none still carries v1.
3. **v1 retired.** A later release removes the v1 identity from the
   accepted set; a v1 trailer is then refused. SC-9 closes here.

At no step does a gate accept a proof it would refuse today, other than a
valid v2 proof.

## What it touches

In the NON-OS/STARKs repository, where these changes are made:

- the challenge field and every challenge draw (`nonos-stark/src/field/`,
  the transcript);
- the attestation point and its identity (`nonos-stark/src/fri_ext/grind.rs`
  `ATTEST_SHAPE`, `nox_verify/src/statements.rs`);
- the soundness statements (`lean/`, `Shield.RoundByRound`, `Shield.Launch`)
  restated for `p^4`, and `12-soundness.md` in `docs`, `PARAMS.md`;
- the attestation proofs in `spec/attest/`, regenerated.

In this repository, once STARKs carries v2:

- the pin of `nox_verify` in [`Cargo.toml:1622`](../../Cargo.toml#L1622 "nox_verify") and
  [`Cargo.lock`](../../Cargo.lock#L469-L471 "nox_verify");
- the gates: [`src/security/kernel_attest.rs`](../../src/security/kernel_attest.rs#L29 "nox_verify"),
  [`src/security/capsule_attest/`](../../src/security/capsule_attest/format.rs#L22 "nox_verify"),
  [`src/process/foreign/seal/hist.rs`](../../src/process/foreign/seal/hist.rs#L64 "nox_verify"),
  [`nonos-bootloader/src/kernel_verify/self_attest.rs`](../../nonos-bootloader/src/kernel_verify/self_attest.rs#L18 "nox_verify") and
  [`self_attest_check.rs`](../../nonos-bootloader/src/kernel_verify/self_attest_check.rs#L20 "attests_under"),
  [`nonos-boot-measure/src/gate/membership.rs`](../../nonos-boot-measure/src/gate/membership.rs#L20 "nox_verify");
- enrolment and checking: [`nonos-stark-enroll/src/stark/prove.rs`](../../nonos-stark-enroll/src/stark/prove.rs#L42 "nox_verify"),
  [`nonos-proof-verify/src/check.rs`](../../nonos-proof-verify/src/check.rs#L21 "nox_verify");
- the trust roots in `nonos-data/trust/policy/` (`kernel_attest_root.bin`,
  `bootloader_attest_root.bin` and their transcripts), resealed, and their
  ledger [`MANIFEST.sha256`](../../nonos-data/trust/MANIFEST.sha256#L810 "policy");
- the proof-ABI pins in [`userland/nonos_proof_abi/src/trust/pins.rs`](../../userland/nonos_proof_abi/src/trust/pins.rs#L22 "nox_verify") and the
  tests that pin images and vectors (`userland/isolation_proofs`,
  `userland/proof_abi_proofs`).

## Open

- The exact v2 proof size and its on-chain verification gas (v1 is
  measured above), on a build within 24,576 bytes with calldata included
  (SC-7).
- The Fp4 round figures, restated and checked in Lean (FORMAL).
- Whether the documentation of the pool verifier v4 describes exists, and where.
- 26 or 27 queries.
