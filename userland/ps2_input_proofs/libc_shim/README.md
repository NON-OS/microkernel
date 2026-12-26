# ps2_input_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the PS/2 driver files that [`ps2_input_proofs`](../README.md) mounts build unchanged ([`Cargo.toml:22`](../Cargo.toml#L22 "ps2_input_proofs_libc_shim")). The driver reaches the i8042 only through `mk_pio_read` and `mk_pio_write`, so a controller model attached behind those two calls sees every byte in order and answers on the same thread before the call returns ([`lib.rs:21`](src/lib.rs#L21 "mk_pio_read")).

| Module | Stands in for |
|---|---|
| [`port.rs`](src/port.rs#L42 "attach") | the port calls, routed to the model a test attaches |
| [`broker/`](src/broker/table.rs#L42 "present") | the device list, claim, port grant and interrupt bind; [`refuse.rs`](src/broker/refuse.rs#L27 "refuse_lines") makes the broker refuse chosen IRQ lines |
| [`userland/ps2_input_proofs/libc_shim/src/input.rs:56`](src/input.rs#L56 "mk_input_event_post") | posted input events, kept; layout and kind numbers from the real libc surface registry |
| [`time.rs`](src/time.rs#L40 "mk_uptime_ms") | a virtual clock that moves one millisecond per read, so a deadline wait ends after a fixed number of polls |
| [`debug.rs`](src/debug.rs#L25 "mk_debug") | the console, kept per thread |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
