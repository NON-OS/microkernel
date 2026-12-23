# attest_doc_proofs

Host test crate that holds the attestation of the kernel encoders to the readers
on the other side of the syscall, and the Proofs window (`capsule_about`) to its
rules. Every file is compiled through `#[path]`, unchanged. The attestation
model is described in
[docs/security/stark-attestation.md](../../docs/security/stark-attestation.md).

## What is under test

- The document check of the window
  (`capsule_about/src/about/data/proofs/check/`), `check_tests.rs` (10), against
  documents the kernel encoder (`src/security/attest_doc/document.rs`) wrote and
  a P-256 key signed. The library of this crate, `tpm::Machine`, is that TPM; the
  screen proofs draw with it.
- The attest policy record: the kernel (`src/security/attest_policy/record.rs`)
  against the reader of libc (`userland/libc/src/attest_policy.rs`),
  `policy_record_tests.rs` (8).
- The `MkBootAttest` record: the kernel encoder
  (`src/security/boot/loader_check/record.rs`) against the reader of libc,
  `boot_record_tests.rs` (5).
- The judge (`capsule_about/src/about/data/proofs/judge/`): the boot chain
  (`chain_tests.rs`, 10), the programs (`census_tests.rs`, 10, and
  `programs_tests.rs`, 10), the facts of the machine (`machine_tests.rs`, 9), the
  document (`document_tests.rs`, 3), its age and the next question
  (`signed_tests.rs`, 3), the firmware entry (`firmware_tests.rs`, 3), the mark
  (`share_tests.rs`, 5) and the title (`verdict_tests.rs`, 10).
- The truth table, `truth_tests.rs` (3): every line, title and program in every
  state against the word `truth.rs` allows it. `truth.rs` matches every state by
  name, so a state without a decision does not build.
- A wrong pass, `green_tests.rs` (3): nothing is green over a kernel that is not
  proven, and every line that is not green says why.
- The copy and the code, `evidence_tests.rs` (4).

96 `#[test]` functions in all.

## Running

```sh
cd userland/attest_doc_proofs
cargo test --release
```

CI runs it through `nix flake check` (`tools/nix/checks.nix`), with overflow
checks on and clippy over all targets.
