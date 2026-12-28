# R: the route and its evidence

Part of the [native runtimes plan](native-runtimes-plan.md). This page
says how R becomes a native NONOS program, what was read to choose that
route and what it costs. It is for someone about to start the R units and
for a reviewer checking the choice of a Fortran compiler.

## The source

R 4.6.2, the `orig` tarball of the Debian package `r-base` 4.6.2-2:
`r-base_4.6.2.orig.tar.xz`, 29,950,564 bytes, sha256
`558d569edc9eeb96a104347495200c544df5fab3679c1410e4ad358044829644`, from
the `Checksums-Sha256` of `r-base_4.6.2-2.dsc` on deb.debian.org. The
tarball fetched from there has that sha256; its top directory is
`R-4.6.2` and its `VERSION` reads `4.6.2`. The libraries R needs come the
same way, from Debian 13 with the fixes it ships: `pcre2_10.46.orig.tar.gz`
(sha256 `8d28d7f2c3b970c3a4bf3776bcbb5adfc923183ce74bc8df1ebaad8c1985bd07`)
with `pcre2_10.46-1~deb13u3.diff.gz` (sha256
`28734c85365f431a4494c2efe2cdb42ed432673f962e421826f3c3b7aa76c4cf`), and
`curl_8.14.1.orig.tar.gz` (sha256
`6766ada7101d292b42b8b15681120acd68effa4a9660935853cf6d61f0d984d4`) with
`curl_8.14.1-2+deb13u7.debian.tar.xz` (sha256
`e0f627ee2b9ae61078b2835edc25c8b94a0b57e180a1bc72dd8636ef260c370b`), the
values of the two `dsc` files; the files fetched have them. Any regex R
code runs reaches pcre2, so the security fixes of the diff (it changes
`pcre2_compile.c`, `pcre2_match.c` and others) are applied, and the 31
patches of the `series` of the curl tarball likewise. pcre2 is built with
`--disable-jit`. zlib 1.3.1, xz 5.8.1, bzip2 1.0.8 and OpenSSL 3.5.10 are the
pins of `userland/nonos_cpython/build.sh`
([`userland/nonos_cpython/build.sh:60-61`](../../userland/nonos_cpython/build.sh#L60-L61 "OPENSSL")):
nine pinned files in all.

## Why a Fortran compiler is needed

The configure of R 4.6.2 stops with "No Fortran compiler found"
(`configure`, line 8672 of the release). The tree holds 49 Fortran files,
outside `tests/`: the reference BLAS (`src/extra/blas`), LAPACK
(`src/modules/lapack`, `dlapack.f` alone 166,700 lines), LINPACK of
`src/appl` and the Fortran of the `stats` package (`portsrc.f`,
`loessf.f`, `ppr.f` and others). Eight of them are Fortran 90:
`la_constants.f90`, `la_xisnan.f90`, `dlartg.f90`, `dlassq.f90`,
`zlassq.f90`, `zlartg.f90`, `blas2.f90` and `cmplxblas2.f90`, and LAPACK
uses the modules of the first two.

## The three Fortran routes

| Route | What it gives | Cost | Verdict |
|---|---|---|---|
| A configure path without Fortran | none: the release has no such option, and an external BLAS and LAPACK still leave `src/appl` and `stats` in Fortran | none | not possible |
| f2c of the Fortran to C (`f2c_20240504.orig.tar.xz` of Debian, sha256 `12a129a1a8d9a1446f29c0a126b29e8d6a3537266921ad1851bda9933b08221b`) | C for the Fortran 77 files only; f2c reads no Fortran 90, so the eight files above and the LAPACK modules stay | one unit to rewrite eight files by hand, and the result is no longer the release | refused |
| LLVM flang of the pinned Nix tree on the build machine, flang-rt for NONOS | every file compiled as the release has it, for `x86_64` and `aarch64` | below | chosen |

The tree takes `llvmPackages_21` and holds it to major version 21 alone
([`tools/nix/pins.nix:31`](../../tools/nix/pins.nix#L31 "llvmPackages_21"),
[`tools/nix/pins.nix:83`](../../tools/nix/pins.nix#L83 "the pin is 21")),
so no code ties its flang to the 21.1.8 of `tools/nonos_llvm/pins.py`
([`tools/nonos_llvm/pins.py:25`](../../tools/nonos_llvm/pins.py#L25 "LLVM_VERSION")).
The nixpkgs of `flake.lock` could not be read here (it is not in the local
store); in an unstable tree, `llvmPackages_21.flang` is 21.1.8 and in the
binary cache, a 58,113,657 byte download, 761,928,512 bytes in the store,
and that tree also has `flang-rt` with a source of its own. So R1 builds
flang-rt for NONOS from the source of the flang it compiles with, the
`src` of `pins.llvm.flang-rt` (as `tools/nix/shell.nix` already exports
the source of compiler-rt,
[`tools/nix/shell.nix:90`](../../tools/nix/shell.nix#L90 "NONOS_COMPILER_RT_BUILTINS")),
not from the tarball of `tools/nonos_llvm`: compiler, module files and
runtime are then one version whatever the pinned revision gives. R1
records `flang --version` in its commit. The compiler is a cross compiler,
so only flang-rt is built for NONOS, as C++ over `userland/nonos_libcxx`;
that is the one new compile of LLVM code in R1.

## What R asks of NONOS

| Part of R | On NONOS | Answer of the route |
|---|---|---|
| the base packages with native code (`stats`, `utils`, `methods`, `graphics`, `grDevices`, `grid`, `splines`, `tools`) and the modules `lapack` and `internet` | R loads each with `dlopen` (`unix/dynload.c` of the `src` tree of the release); the static C library has none | `dynload.c` of the new `nonos_r` directory of `userland` replaces that file: a table from the name of each package and module to its `R_init_` function, all linked into the one program |
| `libcurl` with https, which configure requires (line 53828 of `configure`) | built as a static library over the OpenSSL of the CPython recipe | `r-test` holds no network capability, so no case reaches it |
| `parallel::mcfork`, `system()`, `pipe()` | `fork` is ENOSYS; `system` and `popen` start `/bin/sh -c`, which on a development image runs only Terminal builtins ([`userland/nonos_musl/docs/mapping.md:43`](../../userland/nonos_musl/docs/mapping.md#L43 "popen, system")) | a file that starts a program is a skip with that reason |
| `Rscript` | it `execv`s `R`, and exec in place is ENOSYS | `r-test` embeds R, one case a process; `Rscript` is not carried |
| the library of R (`R_HOME/library`) | larger than a program may be | one pack in the store, as java-test carries its image |
| threads, OpenMP | R runs one thread | built with `--disable-openmp` |
| the bytecode compiler of R | an interpreter of bytecode; it writes no machine code | on |
| X11, Tcl/Tk, readline, ICU, Java | none on NONOS | `--with-x=no --with-tcltk=no --with-readline=no --with-ICU=no --disable-java` |

## The units

1. **R1**, x86_64: flang-rt, the libraries, R and `r-test` with 49 test
   files of R itself, the sets of `tests/Makefile.common` named on
   [the tests page](native-runtimes-r-tests.md). [R1 in full](native-runtimes-r-unit.md).
2. **R2**, aarch64: the same recipe for `aarch64-nonos-user`, flang-rt
   and R again, and the native check for `svc`.
3. **R3**: the examples of the base packages (the `-Ex.R` files R makes
   from 1,483 help pages of `src/library/*/man`) as a second suite of the
   same runner, held to the `tests/Examples/*-Ex.Rout.save` of the release.

## Before 2026-12-14

R1 can be built, checked on the build machine and committed before
2026-12-14 if the pinned Nix tree caches a flang of LLVM 21, as an
unstable tree does; the only new build of LLVM code is flang-rt. Its one
named risk is the install of the base packages by a host R, which the
release does not support ([R1](native-runtimes-r-unit.md), step 7). Its booted run is a guest job of the build runner;
the plan does not count on it.
