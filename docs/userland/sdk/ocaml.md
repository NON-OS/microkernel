# OCaml

This page is for a developer who writes OCaml for NONOS. OCaml 5.5.2 is built as a cross compiler: `ocamlopt.opt` and `ocamlc.opt` run on the build machine and make native NONOS programs over the NONOS C library, with the runtime, the standard library, unix, str, runtime_events and systhreads built for NONOS, and `ocamlrun`, the bytecode interpreter, a NONOS program of its own (`userland/nonos_ocaml`). The OCaml source is compiled as released, with no patch. Status: built. Booted on 2026-12-15 over four boots: 411 cases, pass 280, fail 2, 3 hung, skip 126, against pass 285, skip 126 on Linux; booted on 2026-12-16, cases 243 to 411: pass 41, fail 1, skip 126 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md#a-third-image-2026-12-16)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_ocaml/build.sh target/nonos_ocaml
```

`build.sh` fetches the pinned release, refuses it unless its sha256 is the pinned one, builds a compiler of the same release for the build machine (a cross build needs one first in `PATH`), then runs `configure --target` with `nonos-cc` as the C compiler and `make crossopt` and `make installcross` ([`userland/nonos_ocaml/build.sh:5`](../../../userland/nonos_ocaml/build.sh#L5 "out-dir")). The compiler and the libraries of the target are in `OUT/cross`. For aarch64 each step takes the machine and a directory of its own, with `NONOS_MUSL` naming the C library.

## Hello world

OCaml is compiled, and the build makes a hello world itself: `hello.ml`, compiled by the cross `ocamlopt` into `OUT/hello` ([`userland/nonos_ocaml/build.sh:99-100`](../../../userland/nonos_ocaml/build.sh#L99-L100 "ocamlopt.opt")). It uses the standard library, a second domain and an effect handler ([`userland/nonos_ocaml/hello.ml:21-23`](../../../userland/nonos_ocaml/hello.ml#L21-L23 "Domain.spawn")). The smallest program takes the same command:

```ocaml
let () = print_endline "hello from NONOS"
```

```
target/nonos_ocaml/cross/bin/ocamlopt.opt -o hello hello.ml
```

## How a call reaches NONOS

The runtime is C over the C library, so every call goes through `__nonos_syscall` ([the system call layer](system-calls.md)). Each domain and each systhread is a pthread of the C library. Every object and archive of the target is held to `tools/nonos-native-check objects`, and `ocamlrun` and `hello` to the program check.

## Not served

| What | Why | Code |
|---|---|---|
| natdynlink, `Dynlink` of native code, shared stub libraries | no shared object and no dynamic loader; a bytecode program that needs C stubs is linked with them (`-custom` or `-output-complete-exe`) | [`userland/nonos_ocaml/configure.args:2-4`](../../../userland/nonos_ocaml/configure.args#L2-L4 "--disable-shared") |
| zstd compression of compiled files | zstd is not built for NONOS | [`userland/nonos_ocaml/configure.args:12-13`](../../../userland/nonos_ocaml/configure.args#L12-L13 "--without-zstd") |
| `Unix.fork`, `Unix.execv` and the other `exec` calls, `ocamldebug`, `ocamltest` | ENOSYS: a process starts from signed files, never as a copy; the two tools start processes and are not built. `Unix.create_process` goes to `posix_spawn` instead, which needs ProcessSpawn | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| a `Sys.signal` handler for a signal from another process, or for a fault | no signal reaches a native process from outside it; the C library delivers only a signal a thread raises at itself | [`userland/nonos_musl/overlay/src/nonos/sys.c:489-499`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L489-L499 "do_kill") |

## Into an image

A native OCaml program is a static PIE like a C one, so it becomes a capsule directly, as in [Putting a program into an image](capsules.md), with the program `ocamlopt` wrote as `CAPSULE_PREBUILT_BIN`. The capsule built on this runtime today is the development tool `ocaml-test` ([`userland/capsule_ocaml_test/Capsule.mk:16-17`](../../../userland/capsule_ocaml_test/Capsule.mk#L16-L17 "ocaml-test")), which runs the tests of the release in one program, since `ocamltest` starts each test as a process.

## Checks

`userland/nonos_ocaml/test/run.sh` checks the configuration of the cross compiler, the native check of the programs and that none names `dlopen`; on x86_64 the same objects linked with stock musl run on the build machine and `hello` prints `test/hello.expected`.
