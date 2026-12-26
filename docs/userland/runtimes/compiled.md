# Compiled languages

A compiled language reaches NONOS as a cross build: its compiler runs on the build machine and writes one static PIE that runs as a NONOS capsule, checked by `tools/nonos-native-check` before it is kept. This page gives, per language, the build commands in the tree, what its test capsule runs, and the status of its row; hello world and the refusals of each are on the [SDK pages](../sdk/README.md). Compilers that themselves run on NONOS (clang and ld.lld, rustc and cargo) are built by recipe and have not run on NONOS.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    MUSL[nonos_musl build.sh]:::ring3
    CXX[nonos_libcxx]:::ring3
    DRV[nonos-cc, nonos-c++, nonos-zig, ghc, ocamlopt]:::ring3
    RSTD[nonos-pack.sh and nonos-std]:::ring3
    GO[go with GOOS=nonos]:::ring3
    PROG[static PIE]:::ring3
    CHECK[nonos-native-check]:::trusted
    CAP[dev test capsule]:::ring3
    KERN[kernel]:::ring0
    MUSL -->|libc.a and sysroot| CXX
    MUSL -->|sysroot| DRV
    CXX -->|libc++.a| DRV
    DRV -->|links| PROG
    RSTD -->|links| PROG
    GO -->|links| PROG
    PROG -->|checked| CHECK
    CHECK -->|native| CAP
    CAP -->|started by name from the Terminal| KERN
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## C and C++

The C library is musl 1.2.6 with a native system-call layer ([`build.sh:23`](../../../userland/nonos_musl/build.sh#L23 "VER")); C++ adds libc++, libc++abi and libunwind of LLVM 21.1.8 ([`build.sh:40`](../../../userland/nonos_libcxx/build.sh#L40 "V")), and `nonos-c++` links with `--eh-frame-hdr` so exceptions unwind ([`nonos-c++.in:38`](../../../userland/nonos_libcxx/nonos-c++.in#L38 "eh-frame-hdr")). The commands are those of [`README.md:12`](../../../userland/nonos_libcxx/README.md#L12 "nonos_musl"):

```sh
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
target/nonos_musl/nonos-cc -O2 -o hello hello.c
target/nonos_libcxx/nonos-c++ -std=c++23 -O2 -o app app.cc
```

- **libc-test** links libc-test and the tests of NONOS into one runner that runs the tests in turn, a test that starts threads on a worker thread and the rest in the runner itself, in batches resumed with `libc-test resume` ([`runner.c:60`](../../../userland/nonos_musl/test/runner.c#L60 "main"), [`runner_worker.h:54`](../../../userland/nonos_musl/test/runner_worker.h#L54 "run"), [`Capsule.mk:8`](../../../userland/capsule_libc_test/Capsule.mk#L8 "libc-test resume")). Row O-R2 is open with a booted run of 343 tests, 305 passing; the rest are listed by name in the row. A later image, booted on 2026-12-16, passes 317 of 345 against 322 on Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)).
- **libcxx-test** links the std/containers tests of libc++ into one runner, the runner of libc-test ([`Capsule.mk:5`](../../../userland/capsule_libcxx_test/Capsule.mk#L5 "libcxx-test")). O-R3 is open: 1521 tests linked, not yet run booted.

### clang and ld.lld on NONOS

`userland/nonos_llvm` cross builds clang and ld.lld of LLVM 21.1.8 as static PIEs on the C library and libc++ ([`build.sh:6`](../../../userland/nonos_llvm/build.sh#L6 "clang")). `cc-test` runs them as libraries in one process: it compiles and links hello world and SQLite, checks each ELF, and runs them; until ADR 0006 is reviewed the three run steps record the errno of `posix_spawn` ([`README.md:96`](../../../userland/nonos_llvm/README.md#L96 "posix_spawn")). Only the proof of the recipe has run (`NONOS_LLVM_PROOF=1`); the full build is a job of the build runner ([`README.md:9`](../../../userland/nonos_llvm/README.md#L9 "cc-test")). O-R10 is open.

## Rust

A `std` crate builds with `toolchain/nonos-pack.sh <crate-dir>`, which applies the platform layer and builds with `-Zbuild-std=std,panic_abort` for `x86_64-nonos-user` ([`nonos-pack.sh:19`](../../../toolchain/nonos-pack.sh#L19 "build-std")); the layer traps from Rust, not through the C library ([rust.md](../sdk/rust.md)).

- **std-tests**, the suite of A1, merges `library/std/tests` of the pinned nightly into one libtest program with two named ports ([`merge.py:48`](../../../userland/capsule_std_tests/tools/merge.py#L48 "PORTS")), built with `std,panic_unwind,test` ([`Capsule.mk:8`](../../../userland/capsule_std_tests/Capsule.mk#L8 "panic_unwind")). `userland/capsule_std_tests/run.sh` builds the image, boots it and prints the `test result:` line ([`run.sh:24`](../../../userland/capsule_std_tests/run.sh#L24 "run.sh")). O-R1 is passed: 502 of 504 booted, 0 failed, 511 of 512 on Linux.
- **rustc and cargo** of the pinned nightly are cross built to run on NONOS as the musl triple over the NONOS C library ([`build.sh:6`](../../../userland/nonos_rustc/build.sh#L6 "rustc")). `rustc-test` compiles hello world and builds ripgrep 15.2.0 offline from its vendored crates ([`Capsule.mk:5`](../../../userland/capsule_rustc_test/Capsule.mk#L5 "rustc-test")); proc-macro crates cannot be built, as the target has no dynamic linking ([`README.md:62`](../../../userland/nonos_rustc/README.md#L62 "proc-macro")). Nothing of it has run on NONOS ([`README.md:11`](../../../userland/nonos_rustc/README.md#L11 "nothing")); O-R9 is open.

## Go

Go 1.27.4 with `GOOS=nonos` on amd64 and arm64; the build gives a Go installation for the build machine that also targets NONOS ([`README.md:8`](../../../userland/nonos_go/README.md#L8 "GOOS=nonos")):

```sh
userland/nonos_go/build.sh target/nonos_go
GOOS=nonos GOARCH=amd64 target/nonos_go/go/bin/go build -o prog .
userland/nonos_go/test-std.sh 1 2 3
```

- `go-proof` prints a pass or fail line for threads, futexes, files, sockets, names and `os/exec` ([`main.go:125`](../../../userland/capsule_go_proof/src/main.go#L125 "main")).
- `go-tests` runs each package test binary as its own child ([`main.go:74`](../../../userland/capsule_go_tests/src/main.go#L74 "main")); `test-std.sh [K...]` boots one development image per batch and reports over the serial logs ([`test-std.sh:24`](../../../userland/nonos_go/test-std.sh#L24 "test-std.sh")). `go-std` links the packages that need no network or spawn a batch at a time into one program ([`Capsule.mk:5`](../../../userland/capsule_go_std/Capsule.mk#L5 "go-std")).
- `[store] go_std` names the `go-std` batches of a development image: `3`, `"5-10"` or `[5, 6, 7]`; the first is the tool `go-std`, each further batch K the store capsule `go-std-K`, started with `install go-std-K resume`, one at a time ([`go_std.py:54`](../../../tools/nonos_seal/go_std.py#L54 "prepare")). A batch outside `batches.txt`, a batch named twice or an empty list stops the build ([`spec.py:41`](../../../tools/nonos_go_std/spec.py#L41 "parse")); `python3 -m nonos_go_std steps` writes the steps of one boot that runs them all ([`steps.py:43`](../../../tools/nonos_go_std/steps.py#L43 "steps")).
- O-R4 is open: batches 1-3 of 22, 4,795 tests pass, 13 fail, 216 skip. `go build` on a booted NONOS is not possible yet: `compile.elf` is over the 16 MiB image bound ([`tests.md:46`](../../../userland/nonos_go/docs/tests.md#L46 "go build")); O-R11 is open.

## Zig

`nonos-zig` compiles Zig against the C library and links with `nonos-cc` ([`README.md:15`](../../../userland/nonos_zig/README.md#L15 "nonos-zig")): `userland/nonos_zig/build.sh target/nonos_zig`, then `target/nonos_zig/nonos-zig app.zig -o app`. `zig-test` runs Zig std over the C library ([`zig_test.zig:25`](../../../userland/capsule_zig_test/src/zig_test.zig#L25 "main")); `zig-std` is the std test suite of the pinned source in resumable batches ([`Capsule.mk:5`](../../../userland/capsule_zig_std/Capsule.mk#L5 "zig-std")). O-R8 is open; `zig-std` booted on 2026-12-15: cases 0 to 314 all pass but 2 that hung, and the run from case 315 is not finished; Linux gives total 3406, pass 3374, skip 32 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Other compiled languages

| Language | Build | Test capsule and Linux reference | Status |
|---|---|---|---|
| Embedded Swift 6.2.4 | `bash userland/nonos_swift/build.sh` compiles `hello.swift` with `swiftc.sh` and links it with `nonos-cc` ([`build.sh:24`](../../../userland/nonos_swift/build.sh#L24 "swiftc.sh")) | `swift-embedded-test`: 75 run lines of `test/embedded`; Linux gives pass 75 of total 141, skip 66 ([`README.md:107`](../../../userland/nonos_swift/README.md#L107 "SUMMARY")) | no row; no booted run |
| GHC 9.10.3, cross | `userland/nonos_haskell/build.sh target/nonos_haskell`, then `suite/build.sh` ([`README.md:61`](../../../userland/nonos_haskell/README.md#L61 "build.sh")); gives `OUT/ghc` | `haskell-test`: chosen GHC testsuite cases; Linux gives pass 210 of total 353, skip 143 ([`README.md:112`](../../../userland/nonos_haskell/README.md#L112 "SUMMARY")) | no row; x86_64 alone |
| OCaml 5.5.2, cross | `userland/nonos_ocaml/build.sh target/nonos_ocaml`, then `suite/build.sh` ([`README.md:17`](../../../userland/nonos_ocaml/README.md#L17 "build.sh")) | `ocaml-test`: chosen OCaml testsuite cases ([`Capsule.mk:5`](../../../userland/capsule_ocaml_test/Capsule.mk#L5 "ocaml-test")) | no row; booted on 2026-12-15 over four boots: 411 cases, pass 280, fail 2, 3 hung, skip 126, against pass 285, skip 126 on Linux; booted on 2026-12-16, cases 243 to 411: pass 41, fail 1, skip 126 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)) |
| Dart 3.14.3, ahead of time | `bash userland/nonos_dart/build.sh` builds the runtime and links `dart-hello` ([`build.sh:7`](../../../userland/nonos_dart/build.sh#L7 "nonos_dart")) | none; `test/hello.sh` runs the same objects on Linux | no row; no booted run |

GHC and OCaml are cross compilers because NONOS has no dynamic loader for GHCi or plugins and starts a child only as a signed capsule ([`README.md:15`](../../../userland/nonos_haskell/README.md#L15 "dynamic")).

## Limits

- No compiler runs on a booted NONOS yet: O-R9 (rustc and cargo), O-R10 (clang and lld) and O-R11 (`go build`) are open, and the estimate for a NONOS clang is four times the 16 MiB image bound ([`README.md:73`](../../../userland/nonos_llvm/README.md#L73 "four times")).
- `nonos dev build` builds only a Rust app on the machine today ([`userland/nonos_dev/src/build.rs:77`](../../../userland/nonos_dev/src/build.rs#L77 "Language::Rust")).
- No booted figure exists for C++, Swift, Haskell or Dart; the booted runs of Zig `zig-std` and OCaml `ocaml-test` above are partial.

## Check it yourself

```sh
bash userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/test/check-native.sh
NONOS_LLVM_PROOF=1 userland/nonos_llvm/build.sh target/nonos_llvm-proof
userland/nonos_zig/test/run.sh
(cd tools && python3 -m unittest discover -s nonos_haskell -t .)
userland/capsule_std_tests/run.sh
```
