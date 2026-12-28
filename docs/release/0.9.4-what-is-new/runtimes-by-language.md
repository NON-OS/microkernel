# Runtimes by language

This page lists, language by language, what 0.9.4 adds to the runtimes of NONOS; the table of every language, its capsule and its row is on [runtimes-and-compilers.md](runtimes-and-compilers.md). Each port below is built on the build machine, against the NONOS C library except Rust std and Go, which have their own system layers; all but Dart, .NET and Node.js carry an upstream test suite in one static program that runs as a development capsule on a booted image.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    U[pinned upstream release]:::trusted
    B[build.sh on the build machine]:::ring3
    M[NONOS C library]:::ring3
    P[one static PIE with its suite]:::ring3
    K[kernel MkProcSpawn]:::ring0
    V[records on the console]:::ring3
    L[Linux reference run]:::ring3
    X[refused: incomplete reference]:::refused
    U -->|sha256 checked source| B
    M -->|libc.a and nonos-cc| B
    B -->|linked program| P
    P -->|started as a capsule| K
    P -->|one record a test| V
    V -->|verdicts by test| L
    L -->|missing Linux results| X
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Rust

- `std::process::Command` starts programs: the streams routed, a bare name found in the `PATH` the child sees, and `MkProcSpawn` called ([`spawn.rs:35`](../../../toolchain/nonos-std/sys/process/nonos/spawn.rs#L35 "spawn"), [`search.rs:26`](../../../toolchain/nonos-std/sys/process/nonos/search.rs#L26 "search")); a refused spawn says why, one line for each errno (`refusal.rs`, since replaced by the raw errno, [`calls.rs`](../../../toolchain/nonos-std/sys/process/nonos/calls.rs)). A program this machine built is started only under LocalSign ([`toolchain/nonos-std/sys/pal/nonos/local_spawn.rs:34`](../../../toolchain/nonos-std/sys/pal/nonos/local_spawn.rs#L34 "LOCAL_SIGN")).
- Panics unwind and print backtraces from `.eh_frame_hdr` ([`nonos.rs:1`](../../../toolchain/nonos-std/backtrace/nonos.rs#L1 "unwind")); file locks over the store ([`lock.rs:69`](../../../toolchain/nonos-std/sys/fs/nonos/file/lock.rs#L69 "OP_LOCK")); real file times ([`times.rs:27`](../../../toolchain/nonos-std/sys/fs/nonos/times.rs#L27 "FileTimes")); `peek` and `shutdown` on sockets ([`toolchain/nonos-std/sys/net/connection/nonos/transport/peek.rs:24`](../../../toolchain/nonos-std/sys/net/connection/nonos/transport/peek.rs#L24 "peek"), [`options.rs:42`](../../../toolchain/nonos-std/sys/net/connection/nonos/tcp_stream/options.rs#L42 "shutdown")).
- The std sysroot for `x86_64-nonos-user` is built by its own crate ([`main.rs:18`](../../../toolchain/nonos-sysroot/src/main.rs#L18 "rlibs")). The std integration tests of the pinned nightly run as one capsule, merged by `merge.py` with two named ports ([`merge.py:48`](../../../userland/capsule_std_tests/tools/merge.py#L48 "PORTS")).
- rustc with cargo and rust-lld of the pinned nightly, cross built to run on NONOS; `rustc-test` builds hello world and ripgrep 15.2.0 offline ([`build.sh:6`](../../../userland/nonos_rustc/build.sh#L6 "rustc")). For `nonos dev build`, the musl-hosted toolchain is packed for `/pkg` and runs under the Linux personality ([`__init__.py:16`](../../../tools/nonos_rust_musl/__init__.py#L16 "rustc")).

### C and C++

- **The NONOS C library**: musl 1.2.6 with its Linux system-call layer replaced ([`build.sh:23`](../../../userland/nonos_musl/build.sh#L23 "VER")). Each Linux-numbered call is a function call to `__nonos_syscall`, which answers from NONOS calls and services or refuses with a fixed errno ([`syscall_arch.h:10`](../../../userland/nonos_musl/overlay/arch/x86_64/syscall_arch.h#L10 "__nonos_syscall")); `nonos-cc` links a static PIE with relative relocations only ([`nonos-cc.in:33`](../../../userland/nonos_musl/nonos-cc.in#L33 "static-pie")). Served natively: `futex_waitv` ([`futex_waitv.c:95`](../../../userland/nonos_musl/overlay/src/nonos/futex_waitv.c#L95 "__nonos_futex_waitv")), `eventfd` ([`eventfd.c:6`](../../../userland/nonos_musl/overlay/src/nonos/eventfd.c#L6 "eventfd")), `statx` ([`statx.c:2`](../../../userland/nonos_musl/overlay/src/nonos/statx.c#L2 "statx")), epoll, POSIX timers, AF_UNIX sockets and `posix_spawn`.
- **libc-test** compiled into one runner that runs the tests in turn, a test that starts threads on a worker thread and the rest in the runner itself, in batches ([`runner.c:60`](../../../userland/nonos_musl/test/runner.c#L60 "main"), [`runner_worker.h:54`](../../../userland/nonos_musl/test/runner_worker.h#L54 "run")); `/bin/sh` for `popen` and `system` runs the Terminal command language ([`main.rs:19`](../../../userland/capsule_sh/src/main.rs#L19 "main")).
- **The Rust libc of NONOS** (`userland/libc`) grows its heap on demand from an 8 MiB floor ([`userland/libc/src/heap/growth.rs:35`](../../../userland/libc/src/heap/growth.rs#L35 "FLOOR")) and gains the `MkFamilyFact` wrappers ([`family_fact.rs:34`](../../../userland/libc/src/family_fact.rs#L34 "mk_family_holds")).
- **C++**: libc++, libc++abi and libunwind of LLVM 21.1.8 on the C library ([`build.sh:40`](../../../userland/nonos_libcxx/build.sh#L40 "V")); the test selector keeps a conditioned flag only for a feature clang has ([`select.py:74`](../../../tools/nonos_libcxx_tests/select.py#L74 "FEATURES")). clang and ld.lld of the pinned LLVM, cross built; `cc-test` compiles hello world and SQLite ([`build.sh:6`](../../../userland/nonos_llvm/build.sh#L6 "clang")).

### Go

Go 1.27.5 with a native port, `GOOS=nonos` on amd64 and arm64 ([`build.sh:3`](../../../userland/nonos_go/build.sh#L3 "go1.27.5")); the go tool, compiler, assembler and linker also build as NONOS programs ([`build-tools.sh:2`](../../../userland/nonos_go/build-tools.sh#L2 "cmd")). `go-proof` checks threads, futexes, files, sockets, names and `os/exec` ([`main.go:125`](../../../userland/capsule_go_proof/src/main.go#L125 "main")); `go-tests` runs each package test binary as its own child, as `go test` does ([`main.go:74`](../../../userland/capsule_go_tests/src/main.go#L74 "main")).

### Python

CPython 3.14.11 as one static program with every extension module linked in ([`build.sh:50`](../../../userland/nonos_cpython/build.sh#L50 "PY")). `_posixsubprocess` starts a child with `posix_spawn` ([`posixsubprocess-spawn.patch:1`](../../../userland/nonos_cpython/patches/posixsubprocess-spawn.patch#L1 "posix_spawn")), on a development image alone, where cpython holds ProcessSpawn; pip installs offline from the wheels on the packages drive ([`pip.conf:3`](../../../userland/nonos_cpython/pip.conf#L3 "wheelhouse")).

### JavaScript and WebAssembly

- `js`: QuickJS-ng `qjs` with `qjs:std` and `qjs:os` ([`build.sh:38`](../../../userland/nonos_js/build.sh#L38 "V")); `test262` is its `run-test262`. Node.js 26.15.0: libuv and its test runner are built, node itself is not ([`build-node.sh:8`](../../../userland/nonos_node/build-node.sh#L8 "jitless")).
- `wasm`: wasm3 0.5.0 with a confined WASI preview 1 of this tree ([`build.sh:2`](../../../userland/nonos_wasm/build.sh#L2 "wasm3"), [`wasi.c:49`](../../../userland/nonos_wasm/wasi/wasi.c#L49 "wasi_snapshot_preview1")); `wasm-spec` is the spec test driver of wasm3 rewritten in Rust, so its log compares line for line with Linux ([`main.rs:33`](../../../userland/capsule_wasm_spec/src/main.rs#L33 "main")).

### Zig, the Java runtime and Ruby

- Zig: the pinned release with its Linux system-call layer patched onto the C library ([`build.sh:2`](../../../userland/nonos_zig/build.sh#L2 "Zig")); `zig-test` and `zig-std` ([`zig_test.zig:25`](../../../userland/capsule_zig_test/src/zig_test.zig#L25 "main")).
- Java: OpenJDK 25 with the Zero VM, so HotSpot needs no executable writes ([`build.sh:3`](../../../userland/nonos_java/build.sh#L3 "Zero")); Kotlin programs are class files on that runtime ([`build.sh:6`](../../../userland/nonos_kotlin/build.sh#L6 "kotlin")).
- Ruby: CRuby 4.0.9, a static ruby with its extensions and encodings linked in ([`build.sh:2`](../../../userland/nonos_ruby/build.sh#L2 "CRuby")).

### Other languages

Erlang/OTP with no JIT ([`build.sh:2`](../../../userland/nonos_erlang/build.sh#L2 "Erlang")), Elixir on it ([`build.sh:6`](../../../userland/nonos_elixir/build.sh#L6 "Elixir")), GHC ([`build.sh:6`](../../../userland/nonos_haskell/build.sh#L6 "GHC")), OCaml ([`build.sh:2`](../../../userland/nonos_ocaml/build.sh#L2 "OCaml")), Perl ([`build.sh:2`](../../../userland/nonos_perl/build.sh#L2 "Perl")), PHP ([`build.sh:2`](../../../userland/nonos_php/build.sh#L2 "PHP")), R ([`build.sh:6`](../../../userland/nonos_r/build.sh#L6 "R")), Lua ([`build.sh:2`](../../../userland/nonos_lua/build.sh#L2 "Lua")) and Embedded Swift ([`build.sh:6`](../../../userland/nonos_swift/build.sh#L6 "Swift")) each have a native build and a test capsule. Dart builds ahead of time and links a hello program ([`build.sh:6`](../../../userland/nonos_dart/build.sh#L6 "Dart")); .NET NativeAOT is a probe that does not count as native ([`build.sh:6`](../../../userland/nonos_dotnet/build.sh#L6 "NativeAOT")).

## Changed

- Rust std: file handles no longer cache the pid that opened them, and `create_new` is one exclusive create the file service checks ([`open.rs:18`](../../../toolchain/nonos-std/sys/fs/nonos/file/open.rs#L18 "create_new")); a socket option NONOS lacks answers `Unsupported` instead of a silent success ([`options.rs:20`](../../../toolchain/nonos-std/sys/net/connection/nonos/tcp_stream/options.rs#L20 "Unsupported")).
- CPython keeps its pip wheel for the packages drive, no longer in the store ([`build.sh:22`](../../../userland/nonos_cpython/build.sh#L22 "wheels")).

## Status and limits

The rows and their numbers are on [runtimes-and-compilers.md](runtimes-and-compilers.md#status-and-limits). Of the languages on this page only Rust std has a passed row, O-R1; the ones marked "no row" there have a capsule and no 0.9.4 gate.

## Check it yourself

```sh
bash userland/nonos_cpython/build.sh
bash userland/nonos_wasm/build.sh
bash userland/nonos_zig/build.sh
bash userland/nonos_ruby/build.sh
cargo test --manifest-path userland/capsule_wasm_spec/Cargo.toml
```
