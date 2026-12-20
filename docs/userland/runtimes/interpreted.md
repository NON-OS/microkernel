# Interpreted languages and virtual machines

An interpreter or virtual machine on NONOS is one static program built on the build machine against the NONOS C library, with its standard library and its extensions linked in or carried beside it; the script, class file or module it runs is data, so no code of the language traps into the kernel. This page gives, per language, the build in the tree, what its test capsule runs, and its row; the refusals of each runtime are on the [SDK pages](../sdk/README.md). None of these runtimes has a passed row, and only the interpreters marked below are in a release image.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    MUSL[NONOS C library]:::ring3
    BUILD[language build.sh]:::ring3
    VM[interpreter as one static PIE]:::ring3
    PACK[suite and library in a pack or on /pkg]:::trusted
    CAP[test capsule with its runner]:::ring3
    REC[RUN and SUMMARY records]:::ring3
    LNX[Linux reference run]:::ring3
    JIT[a JIT or writable code]:::refused
    KERN[kernel]:::ring0
    MUSL -->|nonos-cc and libc.a| BUILD
    BUILD -->|links| VM
    VM -->|program| CAP
    PACK -->|scripts and tests| CAP
    CAP -->|started as a capsule| KERN
    KERN -->|refuses writable executable memory| JIT
    CAP -->|serial console| REC
    REC -->|compared by test| LNX
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

Every runtime here first needs `userland/nonos_musl/build.sh target/nonos_musl`; most take `[out-dir [arch]]` with `arch` x86_64 or aarch64 ([`build.sh:6`](../../../userland/nonos_musl/build.sh#L6 "out-dir")).

## Python

CPython 3.14.10 as one static `cpython` with every extension module linked in ([`build.sh:50`](../../../userland/nonos_cpython/build.sh#L50 "PY")): `userland/nonos_cpython/build.sh target/nonos_cpython`. It is the one interpreter a release profile carries as a tool app ([`apps.list:12`](../../../userland/apps.list#L12 "cpython")). `pip` installs offline from the wheelhouse of the packages drive ([`pip.conf:3`](../../../userland/nonos_cpython/pip.conf#L3 "wheelhouse")). `test/cpython-smoke.steps` runs one-liners on a development image; `test/regrtest.steps` runs `cpython /usr/lib/nonos_regrtest.py resume` round after round on an image whose store carries the tests ([`regrtest.steps:4`](../../../userland/nonos_cpython/test/regrtest.steps#L4 "nonos_regrtest.py")). O-R5 is open.

## JavaScript

`js` is QuickJS-ng `qjs` with `qjs:std` and `qjs:os` as one static program: `userland/nonos_js/build.sh target/nonos_js`, then `js app.js` or `js -e '...'` ([`README.md:5`](../../../userland/nonos_js/README.md#L5 "js app.js")). Its capsule is declared and not yet included from `mk/20-build.mk` ([`Capsule.mk:8`](../../../userland/capsule_js/Capsule.mk#L8 "mk/20-build.mk")), so it is carried as any locally built program and starts under a LocalSign vouch ([`README.md:74`](../../../userland/nonos_js/README.md#L74 "LocalSign")). `test262` is the `run-test262` of the same release, with the suite on a packages drive at `/pkg`; `test262/run.sh` builds and boots that image ([`README.md:88`](../../../userland/nonos_js/README.md#L88 "test262/run.sh")). O-R6 is open.

Two QuickJS-ng releases are in the tree. `build.sh` pins 0.15.1 and its comment calls it "the release userland/nonos_qjs vendors" ([`build.sh:38`](../../../userland/nonos_js/build.sh#L38 "V=0.15.1")), but the engine the browser embeds is 0.18.0 ([`quickjs.h:1501`](../../../userland/nonos_qjs/vendor/quickjs.h#L1501 "QJS_VERSION_MINOR"), [`UPSTREAM.md:9`](../../../userland/nonos_qjs/vendor/UPSTREAM.md#L9 "v0.18.0")). `js` and the browser therefore run different engines; the README of `nonos_js` repeats the older claim ([`README.md:8`](../../../userland/nonos_js/README.md#L8 "0.15.1")).

## WebAssembly

`wasm` is the wasm3 0.5.0 interpreter with a WASI preview 1 of this tree: `userland/nonos_wasm/build.sh target/nonos_wasm`, then `wasm [--dir HOST[::GUEST]]... [--env NAME=VALUE]... module.wasm` ([`README.md:9`](../../../userland/nonos_wasm/README.md#L9 "module.wasm")). A module reaches only the directories `--dir` preopens. `wasm-spec` drives the core spec tests against `wasm --repl`, the driver of wasm3 rewritten in Rust ([`main.rs:33`](../../../userland/capsule_wasm_spec/src/main.rs#L33 "main")). O-R7 is open.

## Node.js

Node.js 26.15.0: libuv and its test runner are built for NONOS, and `build-node.sh` holds the jitless V8 build, but no `node` has been built from it ([`README.md:13`](../../../userland/nonos_node/README.md#L13 "no node")). Commands: `userland/nonos_node/build-libuv.sh target/nonos_node`, then `build-node.sh target/nonos_node-build` after the C++ runtime. Part of O-R6, open.

## Java and Kotlin

OpenJDK 25 with the Zero VM, so HotSpot writes no machine code, linked with the launcher into one static `bin/java`: `userland/nonos_java/build.sh target/nonos_java` after `nonos_libcxx` ([`build.sh:3`](../../../userland/nonos_java/build.sh#L3 "Zero")). The JDK build runs on the build runner, and nothing has run on NONOS ([`README.md:24`](../../../userland/nonos_java/README.md#L24 "Not run on NONOS")). `java-test` runs `java -version`, `Hello` and the jtreg tier 1 list in one VM; Kotlin programs are class files `kotlinc` compiles on the build machine, run as `java-test kotlin` ([`Capsule.mk:11`](../../../userland/capsule_java_test/Capsule.mk#L11 "java-test kotlin")). Java is in O-R8, open; Kotlin has no row.

## The other interpreters

| Language | Build | Test capsule | Status |
|---|---|---|---|
| Ruby (CRuby 4.0.9) | `userland/nonos_ruby/build.sh target/nonos_ruby` ([`build.sh:5`](../../../userland/nonos_ruby/build.sh#L5 "nonos_ruby")) | `ruby-test`: bootstrap tests and chosen `test/ruby` files | O-R8 open; `ruby-test` is a development capsule on 2026-12-20 ([`Capsule.mk:16-17`](../../../userland/capsule_ruby_test/Capsule.mk#L16-L17 "ruby-test")); booted on 2026-12-15 it ran to case 149, 97 passed, 26 failed, 20 crashed and 6 were skipped, with no `SUMMARY` ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) |
| Perl 5.42.3 | `userland/nonos_perl/build.sh target/nonos_perl` ([`build.sh:4`](../../../userland/nonos_perl/build.sh#L4 "nonos_perl")) | `perl-test`: chosen `t/` files, each in a perl of its own | no row; booted on 2026-12-15: total 202, pass 177, fail 0, skip 25, the same as Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) |
| PHP 8.4.28 | `userland/nonos_php/build.sh target/nonos_php` ([`build.sh:4`](../../../userland/nonos_php/build.sh#L4 "nonos_php")) | `php-test`: chosen `.phpt` tests, each in an engine of its own | no row; booted on 2026-12-15, `php-test` does not start: `No space left on device` as it writes the suite under `/tmp/php-test`, at 8 GB and at 16 GB of memory ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) |
| Lua 5.5.1 | `userland/nonos_lua/build.sh target/nonos_lua` ([`build.sh:4`](../../../userland/nonos_lua/build.sh#L4 "nonos_lua")) | `lua-test`: the official Lua suite, one file a case | no row; booted on 2026-12-15: total 30, pass 27, fail 1, skip 2, the same as Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)); `lua-test.steps` drives it ([`tests.md:47`](../../../userland/nonos_lua/docs/tests.md#L47 "lua-test.steps")) |
| Erlang/OTP 28.5, no JIT | `userland/nonos_erlang/build.sh target/nonos_erlang` ([`build.sh:4`](../../../userland/nonos_erlang/build.sh#L4 "nonos_erlang")) | `erlang-test`: chosen stdlib and emulator suites | no row; Linux reference by `suite/host.sh` ([`README.md:89`](../../../userland/nonos_erlang/README.md#L89 "erlang-test")); booted on 2026-12-15: total 4250, pass 2178, fail 57, skip 2015, against pass 2197, fail 37, skip 2016 on Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) |
| Elixir 1.20.5 on that BEAM | `userland/nonos_elixir/suite/build.sh target/elixir` after the Erlang builds ([`README.md:35`](../../../userland/nonos_elixir/README.md#L35 "suite/build.sh")) | `elixir-test`: ExUnit files; Linux gives pass 108 of total 117 ([`README.md:109`](../../../userland/nonos_elixir/README.md#L109 "SUMMARY")) | no row |
| R 4.6.2 | `bash userland/nonos_r/build.sh target/nonos_r` ([`build.sh:7`](../../../userland/nonos_r/build.sh#L7 "nonos_r")) | `r-test`: one test file a process | no row; no booted run ([`README.md:100`](../../../userland/nonos_r/README.md#L100 "No booted run")) |
| C# (.NET NativeAOT 10.0.16) | `bash userland/nonos_dotnet/build.sh` ([`build.sh:7`](../../../userland/nonos_dotnet/build.sh#L7 "nonos_dotnet")) | none; `dotnet-hello`, a probe whose runtime archives are built for Linux musl | no row; not native; no booted run ([`probe.md:89`](../../../userland/nonos_dotnet/docs/probe.md#L89 "No booted run")) |

Each test capsule is development only and resumes with `NAME resume` after a batch or a case that ended the process, as [`Capsule.mk:9`](../../../userland/capsule_lua_test/Capsule.mk#L9 "resume") says for `lua-test`. Each language has a steps file under `userland/nonos_<lang>/test/` that drives its capsule on a development image.

## Limits

- No interpreter here has a passed row. Lua, Perl, Erlang and Ruby have the booted figures of 2026-12-15 above, and `php-test` did not start ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)). O-R5, O-R6, O-R7 and O-R8 are open; the rest have no row ([os-apps.md](../../release/0.9.4/os-apps.md#runtimes-and-compilers "O-R5")).
- No runtime may write code at run time, so every JIT is off: V8 jitless, the Zero VM, BEAM without its JIT ([`build-node.sh:8`](../../../userland/nonos_node/build-node.sh#L8 "jitless")).
- Starting a child is `posix_spawn` of a signed program with ProcessSpawn; no runtime has `fork` ([the system call layer](../sdk/system-calls.md)).

## Check it yourself

```sh
bash userland/nonos_cpython/build.sh target/nonos_cpython
userland/nonos_js/test/check-native.sh
userland/nonos_wasm/test.sh
cargo test --manifest-path userland/capsule_wasm_spec/Cargo.toml
grep -n QJS_VERSION_MINOR userland/nonos_qjs/vendor/quickjs.h
grep -n '^V=' userland/nonos_js/build.sh
```
