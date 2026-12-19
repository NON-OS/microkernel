# Runtimes and compilers

A runtime or compiler on NONOS is native when it runs as a NONOS process over the NONOS C library (`userland/nonos_musl`) or the Rust standard library of NONOS (`toolchain/nonos-std`), with no Linux system call in it; otherwise it runs as a guest of the Linux personality. 0.9.4 adds the C library itself, C++, Go, Python, JavaScript, WebAssembly, Zig, Java, Ruby and eleven more languages as native ports, most with a test capsule that carries its upstream suite to a booted image, a .NET probe, and cross builds of rustc with cargo and of clang with lld. What each language brings is on [runtimes-by-language.md](runtimes-by-language.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    M[nonos_musl C library and nonos-cc]:::ring3
    X[nonos_libcxx libc++]:::ring3
    S[nonos-std Rust std]:::ring3
    G[nonos_go GOOS=nonos]:::ring3
    R[interpreters and VMs]:::ring3
    T[test capsules]:::ring3
    C[nonos-native-check]:::trusted
    Q[Linux trap in a program]:::refused
    D[development seal]:::trusted
    K[kernel tool slot]:::ring0
    L[Linux personality]:::ring3
    P[musl-hosted rustc on /pkg]:::ring3
    M -->|libc.a and crt objects| X
    M -->|static PIE link| R
    X -->|libc++.a| R
    R -->|upstream suite inside| T
    S -->|libtest runner| T
    G -->|test binaries| T
    T -->|program bytes| C
    C -->|a raw syscall found| Q
    C -->|native| D
    D -->|dev-only capsule| K
    P -->|Linux calls| L
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The languages

"Dev" marks a capsule with `CAPSULE_DEV_ONLY := 1`: only the seal of a development image signs it. A row says "no row" when no 0.9.4 row in [os-apps.md](../0.9.4/os-apps.md) names the language. A booted result exists only where the row gives one.

| Language | In the tree | How it runs | Capsule | Row, status, numbers |
|---|---|---|---|---|
| Rust std | `toolchain/nonos-std`, `toolchain/nonos-sysroot` | native, nonos-std | `std-tests`, dev ([`Capsule.mk:10`](../../../userland/capsule_std_tests/Capsule.mk#L10 "CAPSULE_SLUG")) | O-R1 passed; A1 passed: 502 of 504 booted, 0 failed, 511 of 512 on Linux |
| rustc and cargo | `userland/nonos_rustc` | native, NONOS C library | `rustc-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_rustc_test/Capsule.mk#L17 "CAPSULE_SLUG")) | O-R9 open; not run on NONOS |
| rustc and cargo for `nonos dev build` | `tools/nonos_rust_musl`, packed to `/pkg` | Linux personality | none | A4.2 open |
| C | `userland/nonos_musl` (musl 1.2.6), `userland/libc` | native, NONOS C library | `libc-test` ([`Capsule.mk:13`](../../../userland/capsule_libc_test/Capsule.mk#L13 "CAPSULE_SLUG")); `sh`, dev ([`Capsule.mk:12`](../../../userland/capsule_sh/Capsule.mk#L12 "CAPSULE_SLUG")) | O-R2 open; booted: total 343, pass 305, fail 27 (Linux: pass 316, fail 19) |
| clang and lld | `userland/nonos_llvm` (LLVM 21.1.8) | native, NONOS C library | `cc-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_cc_test/Capsule.mk#L17 "CAPSULE_SLUG")) | O-R10 open; not run on NONOS |
| C++ | `userland/nonos_libcxx` (LLVM 21.1.8) | native, NONOS C library | `libcxx-test`, dev ([`Capsule.mk:15`](../../../userland/capsule_libcxx_test/Capsule.mk#L15 "CAPSULE_SLUG")) | O-R3 open; 1521 tests linked, not yet run booted |
| Go | `userland/nonos_go` (go1.27.4) | native, `GOOS=nonos` | `go-proof`, `go-tests`, `go-std`, all dev ([`Capsule.mk:20`](../../../userland/capsule_go_proof/Capsule.mk#L20 "CAPSULE_SLUG"), [`Capsule.mk:23`](../../../userland/capsule_go_tests/Capsule.mk#L23 "CAPSULE_SLUG"), [`Capsule.mk:17`](../../../userland/capsule_go_std/Capsule.mk#L17 "CAPSULE_SLUG")) | O-R4 open; partial run, batches 1-3 of 22: 4,795 tests pass, 13 fail, 216 skip; O-R11 open |
| Python | `userland/nonos_cpython` (3.14.10) | native, NONOS C library | `cpython` ([`Capsule.mk:10`](../../../userland/capsule_cpython/Capsule.mk#L10 "CAPSULE_SLUG")) | O-R5 open |
| JavaScript | `userland/nonos_js` (QuickJS-ng 0.15.1), `userland/nonos_node` | native, NONOS C library | `js` ([`Capsule.mk:13`](../../../userland/capsule_js/Capsule.mk#L13 "CAPSULE_SLUG")); `test262`, dev ([`Capsule.mk:11`](../../../userland/capsule_test262/Capsule.mk#L11 "CAPSULE_SLUG")) | O-R6 open; node not yet built |
| WebAssembly | `userland/nonos_wasm` (wasm3 0.5.0, WASI preview 1) | native, NONOS C library | `wasm`, `wasm-spec`, dev ([`Capsule.mk:12`](../../../userland/capsule_wasm/Capsule.mk#L12 "CAPSULE_SLUG"), [`Capsule.mk:12`](../../../userland/capsule_wasm_spec/Capsule.mk#L12 "CAPSULE_SLUG")) | O-R7 open |
| Zig | `userland/nonos_zig` (0.17.1) | native, NONOS C library | `zig-test`, `zig-std`, dev ([`Capsule.mk:13`](../../../userland/capsule_zig_test/Capsule.mk#L13 "CAPSULE_SLUG"), [`Capsule.mk:14`](../../../userland/capsule_zig_std/Capsule.mk#L14 "CAPSULE_SLUG")) | O-R8 open |
| Java | `userland/nonos_java` (OpenJDK 25, Zero VM) | native, NONOS C library | `java-test`, dev ([`Capsule.mk:18`](../../../userland/capsule_java_test/Capsule.mk#L18 "CAPSULE_SLUG")) | O-R8 open |
| Kotlin | `userland/nonos_kotlin` (class files on the Java runtime) | native, on Java | `java-test kotlin`, dev | no row |
| Ruby | `userland/nonos_ruby` (CRuby 4.0.9) | native, NONOS C library | `ruby-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_ruby_test/Capsule.mk#L17 "CAPSULE_SLUG")) | O-R8 open |
| Erlang | `userland/nonos_erlang` (OTP 28.5, no JIT) | native, NONOS C library | `erlang-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_erlang_test/Capsule.mk#L17 "CAPSULE_SLUG")) | no row |
| Elixir | `userland/nonos_elixir` (1.20.5 on that BEAM) | native, on BEAM | `elixir-test`, dev ([`Capsule.mk:19`](../../../userland/capsule_elixir_test/Capsule.mk#L19 "CAPSULE_SLUG")) | no row |
| Haskell | `userland/nonos_haskell` (GHC 9.10.3, cross) | native, NONOS C library | `haskell-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_haskell_test/Capsule.mk#L17 "CAPSULE_SLUG")) | no row |
| OCaml | `userland/nonos_ocaml` (5.5.2, cross) | native, NONOS C library | `ocaml-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_ocaml_test/Capsule.mk#L17 "CAPSULE_SLUG")) | no row |
| Perl | `userland/nonos_perl` (5.42.3) | native, NONOS C library | `perl-test`, dev ([`Capsule.mk:16`](../../../userland/capsule_perl_test/Capsule.mk#L16 "CAPSULE_SLUG")) | no row |
| PHP | `userland/nonos_php` (8.4.28) | native, NONOS C library | `php-test`, dev ([`Capsule.mk:16`](../../../userland/capsule_php_test/Capsule.mk#L16 "CAPSULE_SLUG")) | no row |
| R | `userland/nonos_r` (4.6.2) | native, NONOS C library | `r-test`, dev ([`Capsule.mk:17`](../../../userland/capsule_r_test/Capsule.mk#L17 "CAPSULE_SLUG")) | no row |
| Lua | `userland/nonos_lua` (5.5.1) | native, NONOS C library | `lua-test`, dev ([`Capsule.mk:16`](../../../userland/capsule_lua_test/Capsule.mk#L16 "CAPSULE_SLUG")) | no row |
| Swift | `userland/nonos_swift` (Embedded Swift) | native, NONOS C library | `swift-embedded-test`, dev ([`Capsule.mk:19`](../../../userland/capsule_swift_embedded_test/Capsule.mk#L19 "CAPSULE_SLUG")) | no row |
| Dart | `userland/nonos_dart` (3.14.3, ahead of time) | native, NONOS C library | none; a hello program only | no row |
| C# (.NET) | `userland/nonos_dotnet` (NativeAOT 10.0.16) | a probe; the runtime archives are built for Linux musl, so it does not count as native | none | no row |

Missing: none of the languages the 0.9.4 rows name. No row of the table is passed; only O-R1, O-R2 and O-R4 carry booted numbers.

## New in 0.9.4

### Shared parts

- **One way to call a program native.** `tools/nonos-native-check` disassembles a program or its objects on the build machine and refuses any Linux trap outside the C library, after proving on a planted trap that it sees one ([`nonos-native-check:10`](../../../tools/nonos-native-check#L10 "traps")).
- **Development tool slots.** Each test capsule is embedded only with `nonos-dev-attest` and its own feature ([`dev_tools.rs:22`](../../../src/userspace/tool_capsules/dev_tools.rs#L22 "nonos-dev-attest")), and the registry is split into listed apps, first-party tools and the list that joins them ([`registry.rs:24`](../../../src/userspace/tool_capsules/registry.rs#L24 "embedded_tools")).
- **Comparison against Linux by test.** `python3 -m nonos_libc_compare` (run from `tools/`) compares the verdicts of libc, libc++, Lua, Ruby, Perl, PHP, OCaml, Java, Kotlin, Erlang, Elixir, cc, rustc, Go std or CPython with a complete Linux run, and refuses an incomplete Linux reference ([`__main__.py:16`](../../../tools/nonos_libc_compare/__main__.py#L16 "Compare")).
- **AArch64.** The C library, libc++, CPython, the WebAssembly runtime, Go and Zig build for aarch64 NONOS ([`build.sh:16`](../../../userland/nonos_musl/build.sh#L16 "aarch64")).

## Changed

- Rust programs: spawning, files and sockets of nonos-std changed in behaviour since 0.9.3.5; see [runtimes-by-language.md](runtimes-by-language.md#rust).
- The JavaScript the browser engine embeds (`userland/nonos_qjs`) is QuickJS-ng 0.18.0 ([`quickjs.h:1501`](../../../userland/nonos_qjs/vendor/quickjs.h#L1501 "QJS_VERSION_MINOR")); the `js` tool is built from 0.15.1.

## Status and limits

- **A1** passed (502 of 504 booted, 0 failed). **A1.1** open: an exact copy of an admitted program admitted by its measurement.
- **A2.1** built (part): native runtimes. **A2.2** open: native compilers. **A3** built (part): every runtime on aarch64.
- **O-R1** built; **O-R2** to **O-R14** open, with the numbers in the table. O-R2 lists its stated divergences: no vfork, no named semaphores, no signal from another thread or process.
- rustc, cargo, clang and lld are cross builds whose full build is a job of the build runner; nothing of them has run on NONOS. Node.js has libuv and its test runner built, and no node.
- **O-R12** open (NONOS builds its own userland tools), **O-R14** open (every runtime on aarch64).

## Check it yourself

```sh
cargo test --manifest-path userland/capsule_wasm_spec/Cargo.toml
cargo test --manifest-path userland/capsule_sh/Cargo.toml
bash userland/nonos_musl/build.sh
bash userland/nonos_go/build.sh
tools/nonos-native-check refuses x86_64 target/nonos_musl
(cd tools && python3 -m unittest nonos_libc_compare.test_compare)
tools/nonos-dev-image --with-feature nonos-capsule-libcxx-test
```
