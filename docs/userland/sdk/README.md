# Native programs in every language

This section is for a developer who writes a program for NONOS in a language other than the `no_std` Rust of most capsules. It says, per language, how the repository builds a native NONOS program, what the runtime refuses and why, and how a built program goes into an image as a capsule.

A program is **native** when it is built for the NONOS user target against the NONOS C library (`userland/nonos_musl`) or the NONOS Rust std platform layer (`toolchain/nonos-std`), and no code of the language traps into the kernel by itself. A program under the Linux personality (`userland/capsule_linux`) is not native and is not covered here; [the Linux personality](../linux-personality.md) is.

## Pages in this section

- [The system call layer](system-calls.md): how a call of a C library, Rust std or Go program reaches the kernel, and which calls are refused with which errno.
- [Putting a program into an image](capsules.md): the `Capsule.mk`, the capability word, signing on a development image and the places a tool capsule is registered.
- [C and C++](c-and-cpp.md): `nonos-cc` and `nonos-c++`.
- [Rust](rust.md): `std` programs through the NONOS platform layer.
- [Zig](zig.md): `nonos-zig`.
- [Python](python.md): CPython 3.14.
- [Go](go.md): `GOOS=nonos`.
- [JavaScript and WebAssembly](javascript-and-wasm.md): QuickJS-ng `js`, the wasm3 `wasm` runner and the Node.js port.
- [Java and Kotlin](jvm.md): OpenJDK with the Zero VM, and Kotlin/JVM on it.
- [Ruby](ruby.md), [Perl](perl.md), [PHP](php.md), [OCaml](ocaml.md), [Erlang](erlang.md) and [Lua](lua.md).

## What "built" means here

Every runtime below but Node.js has the status **built**: its build script, its native check and its host tests are in the tree. The JDK itself is made on the build runner, not in this tree, and `ruby-test` was built into the development image booted on 2026-12-15. Of Node.js only libuv is built so far, and no `node` program. Built is not a booted pass. No row of [the 0.9.4 runtime table](../../release/0.9.4/os-apps.md#runtimes-and-compilers) records a booted pass for any of these languages. Three rows record a booted run with failures, and the column below links them. Runs booted on 2026-12-15 and 2026-12-16 outside any row are in [runtime suites booted](../../release/0.9.4/runtimes-booted.md), and the column gives them in short form. Every other NONOS outcome on these pages is a prediction until a booted run of its steps file.

## The languages

| Language | Runtime | Status | Booted record | Build (the repository command) | Capsule today |
|---|---|---|---|---|---|
| [C](c-and-cpp.md) | `userland/nonos_musl`, musl 1.2.6 | built | O-R2: libc-test on a development image, failures listed, row open; on 2026-12-16 a later image passes 317 of 345, against 322 on Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)) | `userland/nonos_musl/build.sh [out-dir [arch]]` | `libc-test` |
| [C++](c-and-cpp.md) | `userland/nonos_libcxx`, LLVM 21.1.8 | built | none (O-R3) | `userland/nonos_libcxx/build.sh [out-dir [arch]]` | `libcxx-test`, development only |
| [Rust](rust.md) | `toolchain/nonos-std` | passed | O-R1: 502 of 504 std tests on a booted image, 0 failed | `toolchain/nonos-pack.sh <crate-dir>` | `std-tests`, development only; std capsules of the image |
| [Zig](zig.md) | `userland/nonos_zig`, Zig 0.17.1 | built | `zig-std` booted on 2026-12-15: cases 0 to 314 all pass but 2 that hung, and the run from case 315 is not finished; Linux gives total 3406, pass 3374, skip 32 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) (O-R8) | `userland/nonos_zig/build.sh [out-dir [arch]]` | `zig-test`, `zig-std`, development only |
| [Python](python.md) | `userland/nonos_cpython`, CPython 3.14 | built | none (O-R5) | `userland/nonos_cpython/build.sh [out-dir [arch]]` | `cpython` |
| [Go](go.md) | `userland/nonos_go`, Go 1.27.4 | built | O-R4: a partial run of `go test std`, row open | `userland/nonos_go/build.sh [out-dir [arch...]]` | `go-std`, `go-tests`, `go-proof`, development only |
| [JavaScript](javascript-and-wasm.md) | `userland/nonos_js`, QuickJS-ng 0.15.1 | built | none (O-R6) | `userland/nonos_js/build.sh [out-dir [arch]]` | `test262`, development only; `js` declared, not included |
| [Node.js](javascript-and-wasm.md) | `userland/nonos_node`, Node.js 26.15.0 | libuv built; no `node` built yet | none (O-R6) | `userland/nonos_node/build-libuv.sh [out-dir [arch]]` | none |
| [WebAssembly](javascript-and-wasm.md) | `userland/nonos_wasm`, wasm3 0.5.0 | built | none (O-R7) | `userland/nonos_wasm/build.sh [out-dir [arch]]` | `wasm`, `wasm-spec`, development only |
| [Java](jvm.md) | `userland/nonos_java`, OpenJDK 25 Zero | built, x86_64 only | none (O-R8) | `userland/nonos_java/build.sh [out-dir [arch]]` | `java-test`, development only |
| [Kotlin](jvm.md) | `userland/nonos_kotlin`, Kotlin 2.5.0 on that JDK | built | none | `userland/nonos_kotlin/build.sh [OUT]` | inside `java-test` |
| [Ruby](ruby.md) | `userland/nonos_ruby`, CRuby 4.0.9 | built | booted on 2026-12-15 to case 149: pass 97, fail 26, crash 20, skip 6, with no `SUMMARY` ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) (O-R8) | `userland/nonos_ruby/build.sh [out-dir [arch]]` | `ruby-test`, development only |
| [Perl](perl.md) | `userland/nonos_perl`, Perl 5.42.3 | built | booted on 2026-12-15: total 202, pass 177, fail 0, skip 25, the same as Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) | `userland/nonos_perl/build.sh [out-dir [arch]]` | `perl-test`, development only |
| [PHP](php.md) | `userland/nonos_php`, PHP 8.4.28 | built | booted on 2026-12-15, `php-test` does not start: `No space left on device` as it writes the suite under `/tmp/php-test`, at 8 GB and at 16 GB of memory ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) | `userland/nonos_php/build.sh [out-dir [arch]]` | `php-test`, development only |
| [OCaml](ocaml.md) | `userland/nonos_ocaml`, OCaml 5.5.2 | built | booted on 2026-12-15 over four boots: 411 cases, pass 280, fail 2, 3 hung, skip 126, against pass 285, skip 126 on Linux; booted on 2026-12-16, cases 243 to 411: pass 41, fail 1, skip 126 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)) | `userland/nonos_ocaml/build.sh [out-dir [arch]]` | `ocaml-test`, development only |
| [Erlang](erlang.md) | `userland/nonos_erlang`, Erlang/OTP 28.5 | built | booted on 2026-12-15: total 4250, pass 2178, fail 57, skip 2015, against pass 2197, fail 37, skip 2016 on Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) | `userland/nonos_erlang/build.sh [out-dir [arch]]` | `erlang-test`, development only |
| [Lua](lua.md) | `userland/nonos_lua`, Lua 5.5.1 | built | booted on 2026-12-15: total 30, pass 27, fail 1, skip 2, the same as Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)) | `userland/nonos_lua/build.sh [out-dir [arch]]` | `lua-test`, development only |

Every runtime built on the C library first needs `userland/nonos_musl/build.sh` for the same machine ([`userland/nonos_musl/build.sh:6`](../../../userland/nonos_musl/build.sh#L6 "out-dir")). `arch` is `x86_64`, the default, or `aarch64`. The build machine runs no aarch64 program, so every aarch64 build is checked as a file alone. A capsule marked "development only" sets `CAPSULE_DEV_ONLY`: only the seal of a development image signs it, and no release image carries it ([`nonos-mk/capsule.mk:214-218`](../../../nonos-mk/capsule.mk#L214-L218 "NONOS_DEV_CAPSULES")).

## What no language is served

These follow from the kernel and the C library, so they hold for every language on these pages.

| Not served | Why | Where |
|---|---|---|
| a JIT, or any code written at run time | MkMmap refuses memory that is both writable and executable, and the C library refuses it before asking | [`src/syscall/microkernel/memory/consts.rs:44`](../../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused"), [`userland/nonos_musl/overlay/src/nonos/map.c:37`](../../../userland/nonos_musl/overlay/src/nonos/map.c#L37 "WX(prot)") |
| `dlopen`, shared objects, native modules loaded from a file | there is no dynamic loader; `nonos-cc` refuses `-shared` and links one static PIE | [`userland/nonos_musl/nonos-cc.in:11-13`](../../../userland/nonos_musl/nonos-cc.in#L11-L13 "-shared") |
| `fork`, `vfork`, `execve` | a process starts only from signed files, never as a copy | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| starting another program without ProcessSpawn | `posix_spawn` asks the kernel for the right first and answers EPERM | [`userland/nonos_musl/overlay/src/nonos/spawn.c:296`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L296 "CAP_PROCESS_SPAWN") |
| IPv6, raw sockets | the socket layer is IPv4 TCP and UDP | [`userland/nonos_musl/overlay/src/nonos/sock.c:334-335`](../../../userland/nonos_musl/overlay/src/nonos/sock.c#L334-L335 "EAFNOSUPPORT") |
| listening for connections from outside the machine | a listen by any capsule but nsh.front is for loopback alone | [`userland/capsule_net_sockets/src/loopback/listen.rs:18`](../../../userland/capsule_net_sockets/src/loopback/listen.rs#L18 "nsh.front") |
| a file mapped shared or to run | the C library maps a file only private and not executable, as a copy, and answers ENODEV otherwise | [`userland/nonos_musl/overlay/src/nonos/map_file.c:62`](../../../userland/nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV") |
| a program image over 16 MiB | the kernel loads no larger ELF | [`src/syscall/microkernel/capsule_load/bounds.rs:27`](../../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX") |

Network access is a capability like any other: a program reaches `net.sockets` only with the Network bit and the peer in its manifest. [Putting a program into an image](capsules.md) says how a capsule asks for it.

## See also

- [libc and the Rust runtimes](../libc.md): `nonos_libc`, `nonos_runtime` and the SDK of `no_std` capsules.
- [Shipping an app](../shipping-an-app.md): a windowed app, from its crate to a row the shell opens by name.
- [Manifests and capabilities](../manifests-and-capabilities.md): how the capability word is fixed.
