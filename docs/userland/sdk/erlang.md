# Erlang

This page is for a developer who writes Erlang for NONOS. Erlang/OTP 28.5 is built with its BEAM emulator native on the NONOS C library: the emu flavor, with no JIT, and the NIFs and drivers of the release linked in statically (`userland/nonos_erlang`). The beam files of kernel, stdlib and compiler are machine independent and are compiled on the build machine by the same release. One patch is applied, `forker.patch`. Status: built. Booted on 2026-12-15: total 4250, pass 2178, fail 57, skip 2015, against pass 2197, fail 37, skip 2016 on Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_erlang/build.sh target/nonos_erlang
```

`build.sh` fetches the pinned release, refuses it unless its sha256 is the pinned one, builds an Erlang of the same release for the build machine (for `escript` and `yielding_c_fun`), then configures with `--host` and `nonos-cc` and builds `erts/emulator` alone with `FLAVOR=emu` ([`userland/nonos_erlang/build.sh:4`](../../../userland/nonos_erlang/build.sh#L4 "out-dir")). The emulator is `OUT/beam`. For aarch64 each step takes the machine and a directory of its own, with `NONOS_MUSL` naming the C library.

## Hello world

```erlang
-module(hello).
-export([main/0]).

main() ->
    io:format("hello from NONOS~n").
```

Beam files are machine independent: `hello.erl` is compiled on the build machine by an Erlang of the same release, which `host.sh` builds, as the beam files of kernel and stdlib are. On NONOS no capsule runs a module of your own yet: see [Into an image](#into-an-image).

## How a call reaches NONOS

The emulator is C over the C library, so every call goes through `__nonos_syscall` ([the system call layer](system-calls.md)). Each scheduler is a pthread of the C library, and the check of input and output is `poll`. Erlang processes are processes of the emulator, not of NONOS, so `spawn` and messages work as anywhere else.

## Not served

| What | Why | Code |
|---|---|---|
| the JIT (`beamasm`) | it writes machine code into memory and runs it; the emu flavor interprets | [`userland/nonos_erlang/configure.args:6`](../../../userland/nonos_erlang/configure.args#L6 "--disable-jit") |
| crypto, ssl, ssh, public_key | crypto needs OpenSSL, which nothing here pins | [`userland/nonos_erlang/configure.args:11`](../../../userland/nonos_erlang/configure.args#L11 "--without-ssl") |
| the socket NIF, SCTP, distribution, epmd | they reach the network, and no network capability is asked for without a written reason | [`userland/nonos_erlang/configure.args:14`](../../../userland/nonos_erlang/configure.args#L14 "--disable-esock") |
| kernel poll | the epoll path is not built; `poll` waits on every descriptor | [`userland/nonos_erlang/configure.args:19`](../../../userland/nonos_erlang/configure.args#L19 "--disable-kernel-poll") |
| `open_port({spawn, ...})`, `os:cmd`, `erl_ddll`, `erlang:load_nif` of a file | no process is started from the emulator and there is no dynamic loader; `test/refused.erl` tries each | [`userland/nonos_erlang/test/refused.erl:16-20`](../../../userland/nonos_erlang/test/refused.erl#L16-L20 "os:cmd") |
| Elixir | not built: its release has no checksum of its own to pin | [`userland/nonos_erlang/README.md`](../../../userland/nonos_erlang/README.md), "Not built, and why" |

## Into an image

The capsule built on this runtime is the development tool `erlang-test` ([`userland/capsule_erlang_test/Capsule.mk:16-17`](../../../userland/capsule_erlang_test/Capsule.mk#L16-L17 "erlang-test")): beam linked with a runner, with the tests of `lib/stdlib/test` and `erts/emulator/test` and the runner carried inside the program. An Erlang program of its own reaches an image the same way, its beam files carried inside such a program, or as a capsule whose program is the `beam` built here and whose beam files are in the store; [Putting a program into an image](capsules.md) has the steps.

## Checks

`userland/nonos_erlang/test/run.sh` checks no JIT, the emu flavor alone, no socket NIF and no kernel poll, the native check of beam and erlang-test, and on x86_64 runs `test/refused.erl` with `fork` and `vfork` answered ENOSYS and holds it to `test/refused.expected`.
