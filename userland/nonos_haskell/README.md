# nonos_haskell: Haskell for NONOS

GHC 9.10.3 (`tools/nonos_haskell/pins.py`), the release nixpkgs carries,
built as a cross compiler: the stage 1 compiler runs on the build machine
and makes native NONOS programs over the NONOS C library
(`userland/nonos_musl`), with the runtime in its plain and threaded ways
and the libraries `ghc-prim`, `ghc-bignum`, `ghc-internal`, `base`,
`array`, `containers`, `deepseq`, `stm` and `transformers` built for NONOS.
The GHC source is compiled as released, with no patch. Nothing here runs
under the Linux personality. It builds for x86_64 alone. This page is for
someone building GHC for NONOS or checking what was built and run.

## The route, and why

- A cross compiler, not a GHC that runs on NONOS: GHC needs a dynamic
  loader for GHCi and Template Haskell, which NONOS does not have. It
  also starts the C compiler and the linker as child programs. NONOS
  starts a child only as a signed capsule with `posix_spawn`
  (`../nonos_musl/overlay/src/nonos/spawn.c:6-7`) and has no exec in
  place (`../nonos_musl/overlay/src/nonos/sys.c:8`). The clang and
  ld.lld of `../nonos_llvm` are such capsules, but GHC itself built for
  NONOS is not. The programs GHC makes need none of this.
- Unregisterised: GHC compiles Haskell and Cmm to C and `nonos-cc`
  compiles that C, so every instruction of a program is one clang
  emitted, and `tools/nonos-native-check` holds it as it holds any C
  program. The registerised routes were tried and are closed: the native
  code generator of x86_64 puts the info tables among the instructions,
  and the check reads their bytes as `int` and refused `containers`,
  `ghc-internal` and `template-haskell`; with those tables apart, the
  native code generator of 9.10.3 writes assembly clang refuses (a local
  label defined twice in the Cmm of the runtime); the LLVM back end of
  9.10.3 takes LLVM 13 to 15 alone. The cost: code through C is slower
  than the native code generator makes, and the threaded runtime has one
  capability (no `+RTS -N`, [`calls.md`](calls.md)).
- The C library is the one of every other native language of NONOS: the
  target is `x86_64-unknown-linux-musl`, the C compiler `nonos-cc`, the
  tools those of LLVM. The runtime is plain C over that library.
- One tool is GNU ld, named by path (`NONOS_MERGE_LD`, else `ld.bfd`):
  the command by which GHC merges the object of a module with its foreign
  stubs (`prepare.sh`). ld.lld 21 `-r` puts some section symbols of the
  merge on no section, and the link of a program then finds an undefined
  symbol with an empty name; `sections.sh` refuses any such object.
- The native bignum of `ghc-bignum` (no GMP), static libraries alone, no
  profiling: the flavour `quick+no_dynamic_libs+native_bignum+no_profiled_libs`.
- Each C function and datum in a section of its own (`hadrian.settings`),
  and every program linked with `--gc-sections`, so that the link keeps
  only what a program reaches. Without them `hello` alone is 16.5 MiB
  stripped, over the 16 MiB the kernel loads
  (`src/syscall/microkernel/capsule_load/bounds.rs`). The `split_sections`
  flavour of hadrian splits the assembly of the native code generator
  and leaves the C of an unregisterised build whole.
- Every object `-fPIC` and every program `-pie`, so that it links as the
  static PIE with relative relocations alone that `nonos-cc` makes and the
  loader of the kernel applies (`hadrian.settings`).
- The runtime features off on NONOS, and why: [`calls.md`](calls.md).

## Installed size

Nothing is installed on NONOS for Haskell: the compiler is a cross
compiler that runs on the build machine, and a program carries the
runtime and the libraries it reaches, linked into its one static PIE.
No GHC that runs on NONOS is built (see Not built, below).

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_haskell/build.sh target/nonos_haskell
userland/nonos_haskell/suite/build.sh target/nonos_haskell
```

`prepare.sh` takes four files of downloads.haskell.org from
`python3 -m nonos_haskell` (run in `tools/`), each refused unless its
sha256 is the pinned one: the source and testsuite tarballs of the release
(their sha256 is the one of the `SHA256SUMS` list of the release; nixpkgs
pins the same source), the static GHC 9.8.1 of Alpine that builds hadrian
and the stage 1 compiler (the hadrian bootstrap plans of 9.10.3 stop at
9.8), and the bootstrap sources of hadrian for 9.8.1. They go to
`target/src-cache` (`NONOS_SRC_CACHE`); `source.py` unpacks the release
under `target/haskell`, refusing links and paths that leave the tree.

`prepare.sh` then makes the boot compiler run in place with clang as its C
compiler, builds hadrian, builds libffi for NONOS (`libffi.sh`) and runs
`configure --target=x86_64-unknown-linux-musl` with `nonos-cc` and the
arguments of `configure.args`. `build.sh` runs hadrian (`JOBS`, default 2)
for the stage 1 compiler and the libraries, then links `hello.hs` with each
runtime. The output: `OUT/ghc`, the compiler to call; `OUT/hello` and
`OUT/hello-threaded`; `OUT/native`, what the native check printed.

## What makes it native

Every object and archive of the target under `_build/stage1/lib` and the
runtime build is held to `tools/nonos-native-check objects`: none traps
into the kernel by itself. `hello`, `hello-threaded` and `haskell-test`
are held to `nonos-native-check program`: a static PIE with relative
relocations alone, every function that traps the function of that name in
the NONOS C library.

## Not built, and why

| Part | Why |
|---|---|
| GHCi, Template Haskell, plugins | a cross compiler runs no code of the target, and NONOS has no dynamic loader |
| shared libraries, `-dynamic` | NONOS has no shared object; `nonos-cc` refuses `-shared` |
| the `unix`, `process`, `directory` and `network` libraries | not among the libraries `build.sh` builds: the cases of `haskell-test` need none of them |
| the native code generator, the LLVM back end | see the route above: the first is refused by the native check or by the assembler, the second takes no LLVM this build has |
| a GHC that runs on NONOS | not built: it needs a dynamic loader for GHCi, and the C compiler and linker it starts must each be a signed capsule |
| aarch64 | not built here: the runtime of an aarch64 build is not proved on NONOS |

## Checks

- `test/run.sh [OUT]`: the native check of `hello`, `hello-threaded` and
  `haskell-test`, none naming `dlopen` or `dlsym`; `hello` compiled again
  and linked with the stock musl (`test/host-cc.sh`) and run here, plain
  and threaded, prints `hello.expected`; linked without the tick, it runs
  under the call probe of `userland/nonos_lua/test/probe.sh` with no call
  left without a case and none refused; `suite/host.sh` gives
  `test/haskell-test.expected`,
  `SUMMARY total 353 pass 210 fail 0 crash 0 timeout 0 skip 143`.
- `cd tools && python3 -m unittest discover -s nonos_haskell -t .`: the
  pins, the unpack, the choice of the cases, the wrap and the pack.
