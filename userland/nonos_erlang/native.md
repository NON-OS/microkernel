# Erlang on NONOS itself

`native.sh` lays out the Erlang toolchain that runs on NONOS: `erl`, the
BEAM emulator of `build.sh` as a NONOS program, with the boot file and the
beam files of kernel, stdlib and compiler. Modules are then written,
compiled and run on a booted image with no build machine. This page is for
someone building that layout, measuring it or using it.

## How it is made

- `erl` is the emulator linked with `native/erl.c` in the place of
  `erl_main.c` of the release (`native/erl.mk`, as `suite/erlang-test.mk`
  links erlang-test). It gives the emulator the arguments erlexec would
  give it for `erl ARGS`: the root, the boot file `start_clean` and the
  `inetrc` of the layout, so the kernel reads names from the hosts file and
  asks for no `inet_gethost`. There is no erlexec, which would start the
  emulator as a process of its own.
- Its emulator flags are those of erlang-test (`suite/runner.c`): Ctrl-C
  ends it, the literal area is 64 MiB, and no scheduler spins while it
  waits ([`calls.md`](calls.md) says why).
- The beam files are those of `host.sh`, machine independent, stripped of
  their debug information and documentation (`beam_lib:strip_files`).

## The layout

```
OUT/toolchain/bin/erl                the emulator, stripped
OUT/toolchain/bin/start_clean.boot   the boot file
OUT/toolchain/lib/APP/ebin           kernel, stdlib and compiler
OUT/toolchain/inetrc                 {lookup, [file]}
OUT/toolchain/sizes.txt              the bytes of each
```

## Size

From builds of the pinned release on the build machine, in bytes:

| Part | x86_64 | aarch64 |
|---|---|---|
| `bin/erl`, stripped | 4 468 512 | 4 215 192 |
| `lib` | 2 463 622 | 2 463 622 |
| total | 6 939 499 | 6 686 179 |

266 files on either machine and no symbolic link; the longest path below
the layout is `lib/compiler/ebin/beam_ssa_destructive_update.beam`, 50
bytes. The beam files are the same bytes for both machines.

## Using it on NONOS

```
export ERL_ROOT=/the/place/of/OUT/toolchain
erl -noshell -eval '{ok, hello} = compile:file("hello")' -s init stop
erl -noshell -pa . -s hello main -s init stop
erl
```

`ERL_ROOT` is required and absolute; without it `erl` ends with status 2.
Every argument goes to init: `-noshell`, `-eval`, `-s`, `-run`, `-pa` and
the like. Emulator flags (`+S` and the like) are fixed and not taken.

## What it does not do

- `erlc` and `escript`: each starts the emulator again as another
  process. `erl -compile`, which erlexec turns into a call of the
  compiler, is not taken either. `compile:file` in the emulator does the
  same work.
- Start a program: `open_port` of a program and `os:cmd` are refused with
  ENOSYS, as in erlang-test ([`calls.md`](calls.md)).
- `crypto` and `ssl`: not built (`configure.args`), and no `epmd`, which
  `build.sh` leaves out with the other programs beside the emulator.

## Checks

`test/native.sh [OUT]`, on an x86_64 build machine: links `native/erl.c`
the same way in the emulator tree of `host.sh`, over the stock musl, and
with `ERL_ROOT` the layout alone: holds a missing or relative `ERL_ROOT`
refused with status 2, compiles a module with `compile:file` and runs it
from `-pa`, and keeps the status `erlang:halt` asks for. `native.sh`
holds the NONOS `erl` to `tools/nonos-native-check program` and to the
16 MiB of an image. No booted run of the layout has been made yet.
