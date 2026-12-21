# nonos_erlang: Erlang/OTP for NONOS

Erlang/OTP 28.5, as the newest patch release of OTP 28 gives it
(`otp_src_28.5.0.10`, pinned in `tools/nonos_erlang/source.py`), with its BEAM emulator built for NONOS
over the NONOS C library (`userland/nonos_musl`): the emu flavor, with no
JIT, and the NIFs and drivers of the release linked in statically. The
beam files of kernel, stdlib and compiler are machine independent and are
compiled on the build machine by the same release (`host.sh`). One patch
is applied, `forker.patch` (`calls.md` says why). Nothing here runs under
the Linux personality. It builds for x86_64 and aarch64. `native.sh` lays
out the toolchain that runs on NONOS itself, `erl` with kernel, stdlib and
compiler ([`native.md`](native.md)). This page is for someone building
Erlang/OTP for NONOS or checking what was built and run.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_erlang/build.sh target/nonos_erlang
userland/nonos_erlang/suite/build.sh target/nonos_erlang
```

For aarch64 each step takes the machine, and each output has a directory
of its own (`target/nonos_musl-aarch64`, `target/nonos_erlang-aarch64`,
with `NONOS_MUSL` naming the first).

`build.sh` takes the source from `python3 -m nonos_erlang` (run in
`tools/`), which fetches `otp_src_28.5.0.10.tar.gz` from the release page
of github.com/erlang/otp into `target/src-cache` (`NONOS_SRC_CACHE`) and
refuses it unless its sha256 is the pinned one, the one the `SHA256.txt`
of the release gives. `source.py` unpacks it under `target/erlang`,
leaving out the links of the tarball and refusing one that leaves the
tree.

The cross build of OTP needs an Erlang of the same release on the build
machine, for `escript` and for `yielding_c_fun`. `host.sh` builds it once
into `target/erlang-host`, over the stock musl the NONOS C library is
made from (`userland/nonos_lua/test/host-musl.sh`), with the arguments of
`configure.args` and the applications of `apps.txt`. `build.sh` then
copies the tree (`prepare.sh`, which applies `forker.patch`), runs
`configure --host=ARCH-unknown-linux-musl` with `nonos-cc` as the C
compiler, the arguments of `configure.args` and the answers of
`config.nonos` for what configure cannot run to find out, and makes
`erts/lib_src` and `erts/emulator` alone, `FLAVOR=emu`. The output:
`OUT/beam`, the emulator; `OUT/build`, the tree `suite/build.sh` links
`erlang-test` in; `OUT/native`, what the native check printed. `JOBS`
(default 2) is the make parallelism. The build tree of one machine takes
387 MB, the Erlang of the build machine 455 MB.

## What makes it native

Every object and archive of the emulator and its libraries is held to
`tools/nonos-native-check objects`: none traps into the kernel by itself.
`beam` and `erlang-test` are held to `nonos-native-check program`: a
static PIE with relative relocations alone, every function that traps the
function of that name in the NONOS C library. `beam` carries the pin table
of those traps, added after the strip by `nonos-native-check pins`
(adr/0008). On each machine 238
objects and archives hold no trap. On x86_64 beam has 6021 relative
relocations and erlang-test 6031, each with 70 functions that trap; on
aarch64, 6323 and 6334, with 67. erlang-test is 13316224 bytes on x86_64
and 13065760 on aarch64, 8856544 of them the carried files.

## Not built, and why

| Part | Why |
|---|---|
| the JIT (`beamasm`, `--disable-jit`) | it writes machine code into memory and runs it, which NONOS does not let a program do; the emu flavor interprets |
| crypto, ssl, ssh, public_key | crypto needs OpenSSL, which nothing here pins (`--without-ssl`); the others need crypto |
| epmd, distribution (`net_kernel`, `peer`, `rpc`, `global`) | they reach other nodes over TCP; no network capability is asked for without a written reason, and none is given here |
| the socket NIF (`socket`, `--disable-esock`) and SCTP | a network interface of their own, left out for the same reason |
| `erl_child_setup`, `heart`, `inet_gethost`, `run_erl`, `to_erl`, `erlexec`, `erlc`, `escript` | programs that start or serve other processes; NONOS starts none from the emulator, and `open_port({spawn, ...})` and `os:cmd` are refused with ENOSYS (`calls.md`) |
| loading of NIFs and drivers from a file (`erl_ddll`, `erlang:load_nif`) | NONOS has no dynamic loader; the NIFs and drivers of the release are linked in |
| kernel poll (`--disable-kernel-poll`) | one call, `poll`, waits on the descriptors of the emulator; the epoll path is not built |
| the terminal library (`--without-termcap`) | every run is `-noshell`; no line editing |
| Elixir | built apart, by `userland/nonos_elixir` from its source, and run by its own capsule, `elixir-test`; erlang-test runs no ExUnit case |
| the applications of `lib/` other than kernel, stdlib, compiler and tools | not asked for (`apps.txt`, `lib/SKIP-APPLICATIONS`) |

## Processes and calls

`calls.md` says how the emulator meets the calls of NONOS: each scheduler
is a pthread of the C library, the check of input and output is `poll`,
and what is refused.

## Checks

- `test/run.sh [OUT [arch]]`: no JIT, the emu flavor alone, no socket NIF,
  no kernel poll; the native check of beam and erlang-test; `trap.c`
  refused. On x86_64 `test/refused.erl` runs on the Erlang of `host.sh`
  with `fork` and `vfork` answered ENOSYS and prints
  `test/refused.expected`, and `suite/host.sh` runs `erlang-test` there
  and gives `test/erlang-test.expected`.
- `cd tools && python3 -m unittest discover -s nonos_erlang -t .`: the
  pin, the unpack, the choice of the cases, the functions the runner
  gives, and the pack.
