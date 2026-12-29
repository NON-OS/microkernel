# wake_slot_proofs

Model-checked proofs for three pieces of the scheduler that end a timed sleep or hand a process to a CPU: the wakes an interrupt had to leave for a later tick ([`slots.rs`](../../src/process/scheduler/dispatch/try_wake/slots.rs)), the tick sweep step for one sleeper whose deadline passed ([`sweep_step.rs`](../../src/process/scheduler/dispatch/sweep_step.rs)), and the slots that name the pid each CPU runs and the one it is leaving ([`on_cpu_slots.rs`](../../src/process/scheduler/selection/on_cpu_slots.rs)). All three are mounted unchanged over the atomics of `loom` ([`lib.rs`](src/lib.rs)), and `loom` runs every interleaving of them against the other CPUs, so a wake that goes unmade and unkept, or a Ready process that no CPU is told of, shows as a failure. It is a test crate only.

## What it proves

- [`model_tests.rs`](src/model_tests.rs) (3 tests): a kept wake whose retry fails is kept again while a slot is free, whatever another CPU keeps meanwhile; two drains and a keeper lose no wake; and a deadline whose wake cannot be made, its state lock held on another CPU, stays in the table for the next tick, which makes it.
- [`on_cpu_tests.rs`](src/on_cpu_tests.rs) (6 tests), over two or three CPUs and a sleeper with a deadline, its waker or the tick sweep, and a switch between: a Ready process is on the run queue and a sleeping one has its deadline in the table, whatever the order; a pid a switch puts out of the slot naming it as left is said claimable, and a refused switch does not name it again; the CPU parked on a sleeper is the one told of its wake; and an idle CPU told of a claimable pid takes it, never while another CPU is on its stack. The steps around the slots keep the order of the kernel source, without its code: the model covers neither the fences against the run queue lock beyond what `loom` models of `SeqCst`, nor a CPU that holds interrupts off, nor the timers.

## Run it

```sh
cargo test --manifest-path userland/wake_slot_proofs/Cargo.toml
```

The crate builds the dev profile at `opt-level = 3` because `loom` exploration is slow unoptimised ([`Cargo.toml`](Cargo.toml)).
