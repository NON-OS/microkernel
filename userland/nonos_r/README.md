# nonos_r: R for NONOS

R 4.6.2 (`tools/nonos_r/pins.py`) built as a cross build for the NONOS C
library (`userland/nonos_musl`): C over that library and Fortran by the
pinned flang 21 on its flang-rt built for NONOS, one static program with
the base packages linked in. The program `r-test` is the same R with the
runner of `suite` in place of its main, carried by the development tool
capsule `userland/capsule_r_test`. Nothing here runs under the Linux
personality. It builds for x86_64, and for aarch64 up to the program check
(below). This page is for someone building
R for NONOS or checking what was built and run.

## The route, and why

- One static program, no shared object: NONOS has no dynamic loader, so
  `libR.a` is linked whole (`--enable-R-static-lib --disable-R-shlib`,
  [`configure.args`](configure.args)) and the packages with native code
  are archives linked into the program ([`static-pkgs.sh`](static-pkgs.sh)).
  [`dynload.c`](dynload.c) takes the place of `unix/dynload.c` and
  answers the path R gives for each package with its entry.
- How R starts a program: the release forks in `unix/sys-unix.c` and
  calls `popen` and `system` of the C library; NONOS has no fork. The port
  file [`proc.c`](proc.c), with [`popen.c`](popen.c), `proc-main.patch`,
  `proc-unix.patch` and `proc-pipe.patch`, applied by
  [`port.sh`](port.sh), starts every program with `posix_spawn` of
  `/bin/sh`. A refused start, or a program the store does not carry, is
  status 127 with no R error, so `utils` loads: `Sys.which("uname")`
  gives `""` and `.osVersion` then starts no `uname`. The end of R removes
  its temporary directory with `R_unlink` in the process, never by `rm`.
  The calls and the cited lines are in [`calls.md`](calls.md).
- The same port is applied to the host R of the Linux reference
  (`suite/host.sh`), so a reference file runs the code a NONOS file runs.
- Fortran: flang 21.1.8 and the flang-rt source of the same version, both
  from the development shell (`NONOS_FLANG`, `NONOS_FLANG_RT_SRC`), never
  one found on PATH ([`flang.sh`](flang.sh), [`flang-rt.sh`](flang-rt.sh)).
- The libraries R links (zlib, bzip2, xz, pcre2, OpenSSL, curl) are built
  for NONOS by [`libs.sh`](libs.sh). The module `internet` is not linked:
  with libcurl and OpenSSL R passes the 16 MiB the kernel loads, and
  r-test holds no network capability.
- Each program is held to `tools/nonos-native-check` and to 16 MiB.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx x86_64
bash userland/nonos_r/build.sh target/nonos_r
```

For aarch64, each of the three takes `aarch64` and writes a directory of
its own (`target/nonos_musl-aarch64`, `target/nonos_libcxx-aarch64`,
`target/nonos_r-aarch64`); the host R stays a program of the build machine.
There every library, flang-rt and the archives of R pass
`tools/nonos-native-check objects`, and R links, but `program` refuses it
before it reads it: the check first refuses the development probe of the
C library, which `-mbranch-protection=standard` gives a
`.note.gnu.property` section, so it refuses every aarch64 program alike.

From the development shell, which sets the flang variables. Every pin is
fetched once into `NONOS_SRC_CACHE` and held to its sha256. Output:
`OUT/bin/R`, `OUT/bin/r-test` (each with its `.full`),
`OUT/share/r-test.pack` (R_HOME and the test files) and `OUT/native`. The
Nix build is `tools/nix/r-test.nix`; the make rule is in
`userland/capsule_r_test/Capsule.mk`.

Installed, R is `OUT/bin/R`, already stripped, 13 134 208 bytes on x86_64,
and the R_HOME a program reads: 485 files of `library`, `etc` and `share`,
21 117 948 bytes, leaving out the `html`, `doc`, `demo`, `po` and
`translations` directories, as the pack does (`tools/nonos_r/pack.py`). The
longest path, 67 bytes, is `library/grDevices/fonts/Montserrat/static/Montserrat-BoldItalic.ttf`.

## The suite

[`suite/cases.txt`](suite/cases.txt) holds every test file of the sets of
`tests/Makefile.common` of the release once (`tools/nonos_r/select.py`
refuses any other list): 43 run lines, with the compare rule and the
locale `make check` gives the file, and 20 skip lines with the reason: the
network, memory past the capsule, hours on the build machine, graphics
devices the build leaves out, the recommended packages, a file that ends
with status 1 on the Linux reference, and five files that start a program
by their own code, which NONOS refuses and Linux runs. `r-test` runs one
file a process (`suite/runner.c`); the records are described in
`userland/capsule_r_test/README.md`.

## Checks on the build machine

| Command | What it shows |
|---|---|
| `python3 -m unittest discover -s tools/nonos_r -t tools` | pins, the unpack, `select.py`, `pack.py`, `starts.py`, and the revert of each check (`test_reverts.py`), the seal pair included |
| `bash userland/nonos_r/suite/check.sh OUT HOST-CC` | the runner on its fixture with every start refused: `SUMMARY total 10 pass 6 fail 2 crash 1 timeout 0 skip 1`, a start past the end refused |
| `bash userland/nonos_r/test/run.sh OUT` | the native check, the call probe, `test/port.sh` and the Linux reference |
| `bash userland/nonos_r/test/port.sh OUT HOST-CC` | R relinked with the stock musl and `test/refuse.c`: `utils` and `stats` load and every start is status 127; with the release files in place of the port, `utils` fails to load |
| `bash userland/nonos_r/test/reverts.sh OUT HOST-CC` | four reverts of the checks that need the built R, each caught |

`HOST-CC` is the host-cc of `userland/nonos_lua/test/host-musl.sh`, over
the stock musl. `test/run.sh` gives, on the build machine:

```
eval-etc.R PASS under the probe, 1 refused by clone, each a start, and no other call refused
Linux reference, no start but those of the port:
SUMMARY total 63 pass 43 fail 0 crash 0 timeout 0 skip 20
```

The Linux reference runs each process under `strace -f -e
trace=clone,clone3,fork,vfork,execve,execveat`: a run line may start only
the programs of [`test/starts.allowed`](test/starts.allowed), the `which`
and `uname` of `utils`, both through `/bin/sh`, and fails on any other
start or on a fork that runs no program (`tools/nonos_r/starts.py`). The
call probe and the port check predict a booted run and are no evidence of
one.

## On NONOS

`tools/nonos-drive --steps userland/nonos_r/test/r-test.steps` on a
development image with `nonos-capsule-r-test`, then `python3 -m
nonos_libc_compare LINUX_LOG SERIAL_LOG --suite r`. No booted run yet.
