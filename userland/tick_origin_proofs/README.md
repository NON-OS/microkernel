# tick_origin_proofs

Host proofs that the aarch64 and riscv64 timer ticks record whether they interrupted user mode, as the x86_64 tick does: the level each takes the origin from, set before the tick runs, and read by the dead-thread switch and band wake. The riscv64 trap frame and its `sstatus` bits are the kernel files, mounted unchanged ([`lib.rs`](src/lib.rs#L2 "riscv64")); the rest is read from kernel source text ([`source.rs`](src/source.rs#L2 "kernel")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `src/arch/riscv64/cpu/csr` (1 file) | [`lib.rs:5`](src/lib.rs#L5 "status") |
| `src/arch/riscv64/interrupts/frame` (2 files) | [`lib.rs:7`](src/lib.rs#L7 "fields"), [`lib.rs:9`](src/lib.rs#L9 "state") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "riscv64") | Mounts the riscv64 `sstatus` bits and trap frame, re-exported at their kernel paths |
| [`source.rs`](src/source.rs#L2 "kernel") | Reads kernel source files for the order they keep |

## What it proves

- [`level_tests.rs`](src/level_tests.rs#L2 "riscv64") (1 test): on riscv64 a trap came from U-mode exactly when `sstatus.SPP` (bit 8) is clear, whatever the other bits hold
- [`counter_tests.rs`](src/counter_tests.rs#L2 "aarch64") (3 tests): on aarch64 the boot CPU advances the clock of the machine before the tick is charged, and system calls, interrupts and aborts are counted
- [`order_tests.rs`](src/order_tests.rs#L2 "aarch64") (2 tests): aarch64 takes the origin from the vector slot and riscv64 from the frame, each recorded before the tick runs
- [`reader_tests.rs`](src/reader_tests.rs#L2 "origin") (2 tests): the dead-thread switch and band wake read the one per-CPU flag that was set, and every architecture reaches the lock-free tick point with its origin

## Run it

```sh
cargo test --manifest-path userland/tick_origin_proofs/Cargo.toml
```

Run on 2026-12-23: 8 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- `order_tests` and `reader_tests` check the order of lines in kernel source; they do not take a timer interrupt.
- The x86_64 tick is the reference here and is not itself proved by this crate.
