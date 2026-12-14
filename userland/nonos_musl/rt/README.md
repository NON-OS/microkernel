# nonos_musl/rt

`nonos_c_rt` is the compiler-rt builtins for C programs on NONOS, built as a static archive from the Rust `compiler_builtins` of the pinned toolchain: the soft 128-bit float and integer helpers clang calls, and `__clear_cache` ([`lib.rs:18`](src/lib.rs#L18 "compiler_builtins")). It stands in for compiler-rt where the host clang ships none for the target. [`build.sh`](../build.sh#L70 "NONOS_RT") builds it only for aarch64 and only when `NONOS_RT` names no other archive, and `nonos-cc` links it after `libc.a` when it finds no other ([`nonos-cc.in:29`](../nonos-cc.in#L29 "libnonos_c_rt")). The archive leaves `memcpy` and its kin to musl, so the `mem` feature stays off.

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L40 "__clear_cache") | `extern crate compiler_builtins`, an empty `__clear_cache` on aarch64, a panic handler that calls the C `abort` |

`__clear_cache` does nothing because a NONOS process never writes memory it can execute: MkMmap refuses a mapping both writable and executable, and EL0 cache maintenance traps with `SCTLR_EL1.UCI` clear ([`lib.rs:32`](src/lib.rs#L32 "MkMmap")).

Build it as `build.sh` does, for `aarch64-nonos-user.json` with `-Zbuild-std=core,compiler_builtins`. On the host, `cargo test --manifest-path userland/nonos_musl/rt/Cargo.toml` stops at E0152 (its `panic_impl` beside `std`), run here on 2026-12-14. It has no tests. See [nonos_musl](../README.md).
