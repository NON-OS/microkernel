# nonos_musl/rt

`nonos_c_rt` is the compiler-rt builtins for C programs on NONOS, built as a static archive from the Rust `compiler_builtins` of the pinned toolchain: the soft 128-bit float and integer helpers clang calls, `__clear_cache` ([`lib.rs:18`](src/lib.rs#L18 "compiler_builtins")), and the complex multiply and divide of `float`, `double` and 128-bit `long double` `_Complex` (`__mulsc3`, `__muldc3`, `__multc3` and the `div` three), which R and its flang-rt need on aarch64. It stands in for compiler-rt where the host clang ships none for the target. [`userland/nonos_musl/build.sh:72`](../build.sh#L72 "NONOS_RT") builds it only for aarch64 and only when `NONOS_RT` names no other archive, and `nonos-cc` links it after `libc.a` when it finds no other ([`nonos-cc.in:29`](../nonos-cc.in#L29 "libnonos_c_rt")). The archive leaves `memcpy` and its kin to musl, so the `mem` feature stays off.

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L48 "__clear_cache") | `extern crate compiler_builtins`, an empty `__clear_cache` on aarch64, a panic handler that calls the C `abort` |
| [`src/complex.rs`](src/complex.rs) | the six complex helpers: the plain product or quotient, and the infinity Annex G of C asks for where both parts come out NaN, as compiler-rt gives it |
| [`src/complex_parts.rs`](src/complex_parts.rs) | the value as C returns it, and the exponent and power-of-two scaling read from the bits, so no libm function is called |
| [`src/complex_tests.rs`](src/complex_tests.rs) | the tests of the helpers, run on the host |

`__clear_cache` does nothing because a NONOS process never writes memory it can execute: MkMmap refuses a mapping both writable and executable, and EL0 cache maintenance traps with `SCTLR_EL1.UCI` clear ([`lib.rs:40`](src/lib.rs#L40 "MkMmap")).

Build it as `build.sh` does, for `aarch64-nonos-user.json` with `-Zbuild-std=core,compiler_builtins`. On the host, `cargo test --manifest-path userland/nonos_musl/rt/Cargo.toml` builds the crate over `std`, the panic handler left out, and runs the tests of the complex helpers. See [nonos_musl](../README.md).
