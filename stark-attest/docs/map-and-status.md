# stark-attest: repository map and status

This page maps the repository and states what the crate does and does not yet do.

## Repository map

```
crates/stark-core/   the engine: field, Poseidon, FRI, AIRs, prover, verifier
cli/                 enroll / verify / selftest, plus the measurement binaries
  src/bin/           emit-bench, soundness, hash-study, compare-bench,
                     regenerate-constants, gen-web-fixture
  tests/             adversarial suite, committer, closed-form agreement, hybrid
verifier-wasm/       the gate as a cdylib for wasm32
web/                 the browser verifier page and its real fixture
lean/                machine-checked facts, core-only, axiom-audited in CI
bench/               the CI-produced measurement records
docs/                the specification and engineering documentation
```

## Status and honesty

- The prover streams per coset; large traces are not memory-bound. The
  poseidon-column path still materializes per-column trees upstream and the
  documentation of the streaming claim is scoped accordingly.
- Soundness of the construction is inherited from its standard components.
  The Lean development machine-checks specific load-bearing facts; it is not
  a soundness proof of FRI, and no independent cryptanalysis of this crate
  has been commissioned yet. Both facts are stated wherever the numbers are.
- Proving is the expensive side; verification is milliseconds. That asymmetry
  is inherent and correct: pay at release, verify everywhere, forever.
- One root commits one set. Changing any member changes the root and
  invalidates every proof; that is the semantics of a set commitment, not a
  limitation. Re-enroll on release, not on iteration.
- The NOX profile modules (`field/fp4.rs`, `nox_params.rs`,
  `nox_transcript.rs`, `fri_nox/`) are frozen as a reference and superseded:
  NOX proofs and their on-chain verifier build on `nox_verify` (v4) from
  NON-OS/STARKs, which the kernel and bootloader gates already use
  (`docs/security/kernel-profile-v2.md`). Nothing reads these modules.
