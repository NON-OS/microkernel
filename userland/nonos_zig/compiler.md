# The Zig compiler on NONOS

`compiler.sh` builds the compiler of the pinned Zig source release
(`tools/nonos_zig/pins.py`) as a NONOS program, so Zig programs can be
compiled on NONOS itself. The program is a Zig program
like any other here: `nonos-zig` compiles it against the NONOS C library and
`nonos-cc` links it into a static PIE. This page is for someone building it,
measuring it or using it on a booted image.

## What it is built as

- x86_64 alone. The aarch64 code generator of the release used up the
  15 GB of the build machine compiling `test/std_libc.zig`, so no aarch64
  compiler is built.
- No LLVM and no lld. The compiler uses its own x86_64 code generator and
  its own ELF linker: the dev environment `x86_64-linux` of `dev.zig` of
  the release, which holds that backend and the ELF linkers and drops
  every other one. clang with LLVM is about four times the bound below
  ([`../nonos_llvm/README.md`](../nonos_llvm/README.md)).
- `compiler-dev.patch` adds `version`, `env`, `help`, `fmt` and `zen` to
  that environment, which otherwise ends the compiler with a panic.
  `targets` stays out: it reads the ABI lists of glibc, which nothing here
  carries.
- `-O ReleaseSmall`, stripped, held to `tools/nonos-native-check program`
  and to the 16 MiB every image is held to
  ([`bounds.rs`](../../src/syscall/microkernel/capsule_load/bounds.rs)).

## The layout

```
OUT/bin/zig       the compiler
OUT/lib/zig       std (patched as build.sh patches it), compiler_rt, ubsan_rt,
                  c and the test runner; the C sources and headers Zig
                  carries for other C libraries are left out
OUT/libc          the NONOS C library as Zig links it (libc-layout.sh):
                  include, crt (rcrt1.o is the NONOS crt1.o), empty
                  crtbeginS.o and crtendS.o, and libc.txt naming them
OUT/sizes.txt     the bytes of each
```

`OUT/libc/libc.txt` names `OUT` itself. A layout moved elsewhere names its
new place there.

## Size

From a build of the pinned release on an x86_64 build machine, in bytes:

| Part | Bytes |
|---|---|
| `bin/zig`, stripped | 11 140 440 |
| `lib/zig` | 18 186 965 |
| `libc` | 3 257 733 |
| total | 32 585 138 |

963 files and no symbolic link; the longest path below the layout is
`lib/zig/std/crypto/pcurves/secp256k1/secp256k1_scalar_64.zig`, 60 bytes.

The same source with dev environment `full`, every backend and linker in,
is 16 023 848 bytes stripped, within 754 KiB of the bound.

## Using it on NONOS

```
export ZIG_LIB_DIR=OUT/lib/zig ZIG_LIBC=OUT/libc/libc.txt
zig build-exe -target x86_64-linux-musl -lc -fPIE -O ReleaseSmall app.zig
```

`-lc` is required: the patched library sends every system call to
`__nonos_syscall` in the C library, so a program without it does not link
(`undefined symbol: __nonos_syscall`). `-fPIE` gives the static PIE the
kernel loads. `-target` is named because the compiler would otherwise take
the machine it detects.

The compiler starts its workers with a stack of 60 MiB each
(`thread_stack_size` in `main.zig` of the compiler source), and NONOS
maps every page of a range when it is made
([`mmap.rs`](../../src/syscall/microkernel/memory/mmap.rs)), so a compile
holds up to 60 MiB a worker. `-j<N>` keeps the workers to N - 1; `-j1`
leaves the work to the main thread, whose stack is 2 MiB
([`constants.rs:34`](../../src/process/userspace/constants.rs#L34 "USER_STACK_SIZE")).

## What it does not do

- Compile C or C++ (`zig cc`, `zig c++`, `zig translate-c`, `@cImport`):
  the dev environment holds no C front end. `cc-test`
  (`userland/capsule_cc_test`) carries clang.
- Start a program: `zig run`, `zig build` and a `zig test` that runs its
  tests start a child with `fork`, which the C library answers with ENOSYS
  ([`sys.c`](../nonos_musl/overlay/src/nonos/sys.c)). `zig test --test-no-exec` builds the
  test program.
- Optimise as LLVM does: `-O` names the safety and size of the code; the
  code generator of the machine does no LLVM pass.

## Checks

`test/compiler.sh [OUT]` builds the same source with the same options
(`OUT/source`) for the build machine, and that compiler, with the library
and C library of `OUT`: prints the pinned version, keeps the commands of
the patch, formats; builds `test/std_libc.zig` for the host with the stock
library, which prints `test/std_libc.expected`; builds the same file for
NONOS into a program `tools/nonos-native-check` takes; and fails to link a
program with no C library. Nothing here runs the
NONOS program: that needs a booted image, and no booted run of it has been
made yet.
