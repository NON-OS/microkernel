# nonos_r: how R meets the calls of NONOS

How R, built by [`build.sh`](build.sh), is answered on NONOS. R is C and
Fortran over the C library and flang-rt, and its code calls the C library,
never the kernel, so every request goes through a C library function and
from there through `__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c`](../nonos_musl/overlay/src/nonos/sys.c "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno. Nothing on this page comes from a booted run: the call probe and
`test/port.sh` of `test/run.sh` are predictions.

## The parts of R, on and off

| Part of R | On NONOS |
|---|---|
| the interpreter, the byte code compiler, the base packages | on: one program, `libR.a` linked whole with the runner (`--enable-R-static-lib --disable-R-shlib`, [`configure.args`](configure.args)) |
| packages with native code (`stats`, `utils`, `methods`, `graphics`, `grDevices`, `grid`, `splines`, `tools`) and the module `lapack` | linked into the program as archives (`static-pkgs.sh`); [`dynload.c`](dynload.c) answers the path R gives for each with its entry, and any other path as `dlopen` of the C library answers it: NONOS has no dynamic loader |
| the module `internet`, libcurl, OpenSSL | off: not linked ([`static-pkgs.sh:26-29`](static-pkgs.sh#L26-L29 "MODULES")), as R would pass the 16 MiB the kernel loads; r-test holds no network capability |
| threads, OpenMP | off: `--disable-openmp`, R runs one thread |
| X11, Tcl/Tk, readline, ICU, cairo, the image libraries | off ([`configure.args`](configure.args)) |
| the time zone | R reads the zoneinfo it installs under `R_HOME/share` with its own code (`--with-internal-tzcode`) |
| BLAS and LAPACK | those of the release, Fortran compiled by the pinned flang and run on its flang-rt for NONOS ([`flang-rt.sh`](flang-rt.sh)) |

## Starting a program

R starts a program in three ways: `system`, `system(intern = TRUE)` and
`pipe()`, each through `/bin/sh -c`, and the release makes each with its
own `fork` (`unix/sys-unix.c`) or with `popen` and `system` of the C
library. NONOS has no fork: the C library answers `fork`, `vfork` and an
`execve` in place with ENOSYS
([`sys.c:737-742`](../nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve")).
The port of how R starts a program, [`proc.c`](proc.c) and
[`popen.c`](popen.c) with `proc-main.patch`, `proc-unix.patch` and
`proc-pipe.patch` (applied
by [`port.sh`](port.sh)), makes every start one `posix_spawn`, never a
fork:

| Start | On NONOS |
|---|---|
| `R_popen` and `R_system` of `main/sysutils.c` | `R_nonos_popen` and `R_nonos_system` ([`proc-main.patch:91`](proc-main.patch#L91 "R_nonos_popen"), [`proc-main.patch:100`](proc-main.patch#L100 "R_nonos_system")) |
| the timeout and process group variants of `unix/sys-unix.c` | `R_nonos_spawn` in place of `fork` ([`proc-unix.patch:26`](proc-unix.patch#L26 "R_nonos_spawn"), [`proc-pipe.patch:43`](proc-pipe.patch#L43 "R_nonos_spawn")); the child end of the pipe is closed whether the start ran or was refused |
| `posix_spawn` of `/bin/sh` | [`proc.c:69`](proc.c#L69 "posix_spawn"): the C library starts a signed program of the store with MkProcSpawn, and refuses with EPERM a process that holds no ProcessSpawn ([`spawn.c:296`](../nonos_musl/overlay/src/nonos/spawn.c#L296 "CAP_PROCESS_SPAWN")) and with ENOENT a program the store does not carry |
| the own process group of the timeout and process group variants | NONOS has no process groups: the C library refuses `POSIX_SPAWN_SETPGROUP` with ENOTSUP ([`spawn.c:295`](../nonos_musl/overlay/src/nonos/spawn.c#L295 "ENOTSUP")), checked before ProcessSpawn, and `proc.c` then starts the program again in the group of R ([`proc.c:70`](proc.c#L70 "ENOTSUP")), so the start is refused or made as for any other start |
| the signals of the child of a timeout variant | as the fork of the release left them: SIGCHLD unblocked, SIGTTIN and SIGTTOU at their default (`POSIX_SPAWN_SETSIGMASK`, `POSIX_SPAWN_SETSIGDEF`, which the C library keeps) |
| a refused start | status 127, printed nothing, no R error: `system` gives 127 ([`proc.c:116`](proc.c#L116 "127 << 8")); `system(intern = TRUE)` and `pipe()` read an empty stream, `/dev/null` ([`popen.c:47`](popen.c#L47 "/dev/null")), whose close gives 127, and `do_system` raises no error for it ([`proc-pipe.patch:73`](proc-pipe.patch#L73 "R_nonos_refused")) |
| the temporary directory at the end of R | removed by `R_unlink` of `main/platform.c` in the process, never by `rm -Rf` ([`proc-main.patch:80`](proc-main.patch#L80 "R_unlink")) |

r-test holds no ProcessSpawn (`userland/capsule_r_test/Capsule.mk`), so
every start of r-test is refused. On Linux an R that loads `utils`
makes two starts: `Sys.which("uname")` runs `which`, and `.osVersion`
runs `uname -a` only when that finds `uname` (`utils/R/sessionInfo.R`
of the release, lines 21 to 27). R has no configure path that asks
`uname()` of the C library there. On NONOS the first start is refused
and reads as status 127: `Sys.which` gives `""`, so `.osVersion` starts
no `uname`, `osVersion` is `NULL`, and `utils` loads after one start. `test/port.sh` shows it on the
build machine, R linked with the stock musl and `test/refuse.c`, which
refuses every start as NONOS does; the same link with the files of the
release fails there.

The five test files that start a program by their own code are skip lines
of `suite/cases.txt`: NONOS refuses each start, Linux runs it, so no
Linux reference can stand for them.

## Files, time and memory

| Part of R | On NONOS |
|---|---|
| the session temporary directory, `tempfile` | under `/tmp`, a directory of the vfs service, gone with the boot |
| `Sys.time`, `proc.time` | `clock_gettime` of the C library; `proc.time` reads the CPU time the kernel keeps through `getrusage`, all of it as user time ([`cputime.c`](../nonos_musl/overlay/src/nonos/cputime.c "__nonos_getrusage")) |
| memory | `malloc` of the C library over anonymous `mmap`; a mapping both writable and executable is refused, and R makes none |
| signals | the handlers R installs are kept by `sigaction`; only a signal a thread raises at itself is delivered (`sys.c`, the header) |
