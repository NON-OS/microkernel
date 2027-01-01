# clock_resolve_proofs

A host proof for the kernel boot wall-clock source picker,
`src/sys/clock/resolve.rs`, included through `#[path]`. It decides which
TSC-frequency source and which epoch source the clock uses at boot, in
priority order, and asks a lower-priority source only when a higher one
gave nothing. `tests.rs` holds the priority and laziness rules.
`running_tests.rs` holds `src/sys/clock/running.rs`: the running clock gives
the date where the hardware clock cannot, once it was set and never before.
`scale_tests.rs` holds `src/arch/aarch64/timer/generic/scale.rs`: the aarch64
counter in nanoseconds, exact and still moving after months.

Run: `cargo test` in this directory. Timekeeping is described in
[Interrupts and time](../../docs/internals/interrupts.md).
