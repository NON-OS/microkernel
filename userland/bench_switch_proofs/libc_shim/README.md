# bench_switch_proofs libc_shim

A host stand-in for `nonos_libc`, built under that crate name so the switch
probe compiles unchanged on the host
([`Cargo.toml:15`](Cargo.toml#L15 "nonos_libc")). Its only user is
[`bench_switch_proofs`](../README.md)
([`../Cargo.toml:19`](../Cargo.toml#L19 "libc_shim")).

Each notification is a word of pending bits and a condition variable in a
slot table, taken and cleared by a wait as the kernel does
([`userland/bench_switch_proofs/libc_shim/src/lib.rs:97`](src/lib.rs#L97 "ntf_wait")); the worker seat is a host
thread ([`userland/bench_switch_proofs/libc_shim/src/lib.rs:116`](src/lib.rs#L116 "WorkerSeat")).
[`src/model.rs`](src/model.rs) lets a test make the next object fail, drop
every signal, and count the notifications left.

## Limits

It models the calls the probe makes and nothing else; no timing it gives
stands for the kernel.
