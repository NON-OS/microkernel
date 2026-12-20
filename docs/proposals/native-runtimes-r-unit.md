# R1: R on x86_64 NONOS with r-test

Part of the [native runtimes plan](native-runtimes-plan.md), the first
unit of [the R route](native-runtimes-r.md). This page names every file R1
adds or changes and the recipe it runs. It is for the person who builds R1
and the reviewer who holds it to this page. Its tests, reverts and
registration are on [the next page](native-runtimes-r-tests.md).

## Subject and scope

`r: run chosen tests of R 4.6.2 on the C library of NONOS`, one commit,
x86_64 alone, the layout of `userland/nonos_haskell` and
`userland/capsule_haskell_test`. aarch64 is R2.

## New files

Each path is given from the top directory of the repository it goes in.

| Top directory | Path in it | What it holds |
|---|---|---|
| tools | `nonos_r/pins.py` | the nine files of [the R page](native-runtimes-r.md) (seven tarballs and the two Debian patch sets) with URL and sha256; `llvm-project-21.1.8.src` taken from `tools/nonos_llvm/pins.py` for libc++, not pinned twice |
| tools | `nonos_r/source.py`, `__main__.py`, `__init__.py` | fetch into `NONOS_SRC_CACHE`, refuse a sha256 that differs, unpack with `tools/nonos_rust_musl/tree.py` (no link, no member outside the top directory), apply the pcre2 diff and the curl `series` and refuse a patch that does not apply |
| tools | `nonos_r/select.py`, `pack.py` | read `cases.txt`, refuse an unknown line or a missing file, pack `R_HOME` and the test files in the format of `tools/nonos_ruby/pack.py` |
| userland | `nonos_r/build.sh` | the recipe below |
| userland | `nonos_r/flang-rt.sh` | flang-rt for `x86_64-nonos-user` over the C library and libc++, from `NONOS_FLANG_RT_SRC` |
| userland | `nonos_r/libs.sh` | static zlib, xz, bzip2, pcre2, OpenSSL and curl for NONOS |
| userland | `nonos_r/configure.args` | the options of configure, one a line, each with its reason |
| userland | `nonos_r/dynload.c` | the table of the base packages and modules: `loadLibrary` answers the path R gives for a known package (`R_HOME/library/NAME/libs/NAME.so`) or module (`R_HOME/modules/R_ARCH/NAME.so`) with its entry and any other path with the error text of `dlopen`; `dlsym` answers `R_init_NAME` |
| userland | `nonos_r/proc.c`, `popen.c`, `proc-main.patch`, `proc-unix.patch`, `proc-pipe.patch`, `port.sh` | the port of how R starts a program, for the R of NONOS and the host R alike (below) |
| userland | `nonos_r/static-pkgs.sh` | builds each package with native code as an archive, not a shared object, and links them into R; each symbol an archive defines but `R_init_NAME` takes the prefix `NAME__`, as a shared object keeps its symbols to itself (`stats` and `grid` both define `getListElement`) |
| userland | `nonos_r/calls.md` | each part of R on NONOS, on or off and why, as `userland/nonos_erlang/calls.md` |
| userland | `nonos_r/README.md` | what is built, how, what is refused |
| userland | `nonos_r/suite/runner.c`, `case.h`, `cases.h`, `records.h`, `start.h`, `embed.c`, `end.c` | `r-test`: writes the pack under `/tmp/r-test`, keeps its place in `/tmp/r-test.at` with `userland/nonos_perl/suite/place.h`, runs one case a process as `R < FILE` does ([the runner](native-runtimes-r-runner.md)), records `RUN`, `PASS`, `FAIL`, `CRASH`, `SKIP`, `BATCH`, `SUMMARY` |
| userland | `nonos_r/suite/cases.txt` | one line for each of the 49 files of the set and the 14 left out: run or skip, the compare rule, the reason of a skip ([tests](native-runtimes-r-tests.md)) |
| userland | `nonos_r/suite/build.sh`, `host.sh`, `check.sh`, `fixture/` | link `r-test`, run the same runner on the build machine for the Linux reference, check the runner on the fixture |
| userland | `nonos_r/test/r-test.expected`, `r-test.steps`, `run.sh` | the Linux reference records, the steps file for `tools/nonos-drive`, the host checks (the call probe is `userland/nonos_lua/test/probe.sh`) |
| userland | `nonos_r/test/port.sh`, `refuse.c`, `port.R`, `starts.allowed`, `reverts.sh` | the check of the port with every start refused, the starts the Linux reference may make, the reverts that need the built R |
| userland | `capsule_r_test/Capsule.mk`, `README.md` | the dev-only capsule |
| mk | `42-store-r-test.mk` | `/usr/lib/r-test.pack` in the store, as `mk/42-store-java-test.mk` |
| tools | `nix/r-test.nix` | the Nix build of the same recipe, every pinned file by `pkgs.fetchurl` with its sha256, flang from `pins.llvm.flang`, flang-rt from the `src` of `pins.llvm.flang-rt`, an assert that the major version of both is 21 |
| tools | `nix/shell.nix` (changed) | `pins.llvm.flang` in the development shell, `NONOS_FLANG` set to its `flang`, and `NONOS_FLANG_RT_SRC` set to the `src` of `pins.llvm.flang-rt`, so the make path takes the compiler and runtime source of `flake.lock`, never a flang found on `PATH` |
| tools | `nonos_r/starts.py` | the starts of one process of the Linux reference, read from its trace and held to `starts.allowed` |
| tools | `nonos_r/test_*.py` | the host tests of the tools and their reverts ([tests](native-runtimes-r-tests.md)) |
| tools | `nonos_libc_compare/test_r.py` | the `r` suite of the compare tool |

## The port of how R starts a program

R starts a program with its own `fork` in `unix/sys-unix.c` or with
`popen` and `system` of the C library, and `R_CleanTempDir` runs `rm -Rf`
at the end of every R. NONOS has no fork
([`userland/nonos_musl/overlay/src/nonos/sys.c:741-746`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L741-L746 "SYS_execve")).
`port.sh` patches the R tree and copies `proc.c` and `popen.c` into it:
every start is one `posix_spawn` of `/bin/sh`
([`userland/nonos_r/proc.c:69`](../../userland/nonos_r/proc.c#L69 "posix_spawn")),
a refused start is status 127 with no R error and an empty stream
([`userland/nonos_r/popen.c:47`](../../userland/nonos_r/popen.c#L47 "/dev/null")),
so `Sys.which` gives `""` and `utils` and `stats` load, and
`R_CleanTempDir` removes the directory with `R_unlink` in the process
([`userland/nonos_r/proc-main.patch:80`](../../userland/nonos_r/proc-main.patch#L80 "R_unlink")).
`userland/nonos_r/calls.md` cites each start. The host R of the Linux
reference carries the port too: its runs start only `test/starts.allowed`.

## The recipe, `userland/nonos_r/build.sh OUT`

1. Fetch and check every pin (`python3 -m nonos_r fetch`). Refuse to go
   on when `NONOS_FLANG` or `NONOS_FLANG_RT_SRC` is unset; compile with
   `$NONOS_FLANG` alone and print its `--version` for the commit.
2. `flang-rt.sh`: CMake of `$NONOS_FLANG_RT_SRC/runtimes` with
   `LLVM_ENABLE_RUNTIMES=flang-rt`, `CMAKE_C_COMPILER` and
   `CMAKE_CXX_COMPILER` the `nonos-cc` and `nonos-c++` of
   `userland/nonos_musl` and `userland/nonos_libcxx`, static only,
   `-j2`. Output `libflang_rt.runtime.a`, held to
   `tools/nonos-native-check objects x86_64`.
3. `libs.sh`: the six libraries, static, `--host=x86_64-linux-musl` with
   `CC=nonos-cc`, each object held to the native check.
4. The host R (`host.sh`): the same tarball configured for the build
   machine with the same options, the flang of the shell and the C
   compiler of the shell over its glibc; it also makes `isas-tests.R`
   from `isas-tests.Rin` (`tests/Makefile.common` does this with
   `R < isas-tests.Rin`).
5. R configure as a cross build: `--build=x86_64-pc-linux-gnu
   --host=x86_64-linux-musl`, `CC=nonos-cc`, `CXX=nonos-c++`,
   `FC="$NONOS_FLANG --target=x86_64-unknown-linux-musl"`, `FLIBS` the flang-rt
   archive, `--enable-R-static-lib --disable-R-shlib
   --without-recommended-packages` and `configure.args`, so configure runs
   no program it builds; the answers it cannot find by compiling alone are
   given in `configure.args` as cache variables, each with its reason.
6. `dynload.c` in place of `unix/dynload.c` of the R `src` tree and the
   port above; `static-pkgs.sh` builds `stats`, `utils`, `methods`,
   `graphics`, `grDevices`, `grid`, `splines`, `tools` and the module
   `lapack` as archives. The module `internet` and libcurl and OpenSSL
   (5 MB) are left out of the link, which they would take past 16 MiB;
   configure still needs libcurl, so `libs.sh` builds it.
7. `make -j2` of `src` without `src/library`: with `R_EXE` set to the host
   R, the make stops at `makebasedb.R` of `base`, as the host R runs in its
   own home. The library is the one the host R of the same tarball and
   options installed and byte compiled, without the `libs` of each package,
   which `static-pkgs.sh` makes for NONOS. The manual of the release says
   cross building is not possible (`doc/manual/R-admin.texi`, line 240).
   The lazy-load databases are taken to be the same on both, one version,
   one byte order; a value that differs by platform is found by the cases
   and stops R1 rather than being patched over.
8. Link `bin/exec/R` and `r-test`; `tools/nonos-native-check program
   x86_64` on both; both refused over 16 MiB, as
   `userland/nonos_perl/suite/build.sh` refuses a larger program.
9. `pack.py`: `R_HOME` (`library`, `etc`, `share` and the files of `doc`,
   whose `COPYING` and `KEYWORDS.db` cases read; the help pages stay, as
   `example()` reads them; no manuals, demos or translations), the test
   files and their `.Rout.save` into `OUT/share/r-test.pack`.

## What R1 does not change

The kernel, the C library, the capability set of any other capsule and
every release image. The port changes R alone. It changes one trust-path
file, the seal, to refuse its pack in a release
([tests](native-runtimes-r-tests.md)). If the call probe of step 8 finds a
call the C library refuses that the cases need, R1 lists it in `calls.md`
and the case becomes a skip; a change of the C library is its own unit
with its reverts entries.

## Disk and time

The cached flang store path is about 0.8 GB (in an unstable tree), the R
build tree about 1 GB and flang-rt about 0.3 GB. At `-j2` R builds in
tens of minutes; R1 states the figure in its commit, not here.
