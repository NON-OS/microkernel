# Language runtimes and building on the machine

Agents can only build what NØNOS compiles and runs, and developers publish
only what they can build, so every language must be native on x86_64 and
arm64.

## What exists

The Rust standard library through `-Zbuild-std`, with crates.io tools built
against it; the NØNOS C library with libc-test; CPython 3.14 native; a Go
port for amd64; QuickJS in the browser; the Linux personality for
unmodified Linux binaries.

## Release gates

| Row | Scope | Gate |
|---|---|---|
| A1 | the full Rust standard library platform layer: threads, file system, network (through grants), time, process | the test suite of the standard library itself passes on a booted image, counts published |
| A2.0 | every Linux call the stock toolchains make | served by the Linux personality |
| A2.1 | native runtimes: Rust, C (POSIX libc), C++ (libc++), Go, Python with the full standard library and offline pip, JavaScript (standalone and Node-compatible), WASM | each runs its own test suite on a booted image |
| A2.2 | native compilers: rustc and cargo, clang and lld, go build | clang builds a large C project and a C++ project; NØNOS builds its own userland tools |
| A3 | every runtime and capsule for `aarch64-nonos-user`; toolchains as signed packages | the same suites on the M5 and QEMU virt |
| A4 | `nonos dev`: new, grant, confirm, build, sign with the developer root, prove locally, install, open, publish | an application built on NØNOS from source, installed, and listed on a second machine |
| S2 | the selftest linux lane | passes |
