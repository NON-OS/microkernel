# wake_slot_proofs

Model-checked proofs for two pieces of the scheduler that end a timed sleep: the wakes an interrupt had to leave for a later tick ([`slots.rs`](../../src/process/scheduler/dispatch/try_wake/slots.rs)), and the tick sweep's step for one sleeper whose deadline passed ([`sweep_step.rs`](../../src/process/scheduler/dispatch/sweep_step.rs)). Both are mounted unchanged over the atomics of `loom` ([`lib.rs`](src/lib.rs)), and `loom` runs every interleaving of them against the other CPUs, so a wake that goes unmade and unkept shows as a failure. It is a test crate only.

## What it proves

- [`model_tests.rs`](src/model_tests.rs) (3 tests): a kept wake whose retry fails is kept again while a slot is free, whatever another CPU keeps meanwhile; two drains and a keeper lose no wake; and a deadline whose wake cannot be made, its state lock held on another CPU, stays in the table for the next tick, which makes it.

## Run it

```sh
cargo test --manifest-path userland/wake_slot_proofs/Cargo.toml
```

The crate builds the dev profile at `opt-level = 3` because `loom` exploration is slow unoptimised ([`Cargo.toml`](Cargo.toml)).
