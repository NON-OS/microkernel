# sync_proofs

Host-runnable proofs that the kernel synchronisation primitives satisfy the
properties their Lean models state.

The sequence discipline of the seqlock (`src/sys/sync/seqlock`) is pulled in
verbatim through `#[path]`, so the proofs run against the code the kernel
executes, not a copy of it. `src/race_tests.rs` runs the lock itself
under concurrent writers and readers (NKA-2026-038).

- `src/spec` restates the contract in plain Rust, independent of the
  implementation.
- `src/refinement_tests.rs` runs the real functions against the spec over
  sampled inputs (`cargo test`).
- `src/kani_proofs.rs` proves the same properties for every input with Kani
  (`cargo kani`).

The Lean model is `verification/lean/Nonos/Seqlock.lean`. The counting
semaphore it once covered had no caller and was deleted from the kernel.

Run:

    cargo test --release
    cargo kani

`nix flake check` runs the tests as `proofs-sync_proofs`; the
`proof-crates-kani` job in `verify.yml` runs the Kani harnesses. See
[the proofs page](../../docs/handbook/verification/proofs.md).
