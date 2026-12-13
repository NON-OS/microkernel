# R1: the case set and the runner

Part of the [native runtimes plan](native-runtimes-plan.md); the files and
recipe of R1 are on [the R1 page](native-runtimes-r-unit.md), its checks
on [the tests page](native-runtimes-r-tests.md). This page says which test
files of R 4.6.2 `r-test` carries and how it runs each one so that its
output can be held to the `.Rout.save` of the release. It is for the
person who writes `userland/nonos_r/suite` and the reviewer of its
verdicts.

## The case set

The sets of `tests/Makefile.common` of the release that `make check-all`
runs, as `tests/Makefile.in` leaves them when R is configured
`--without-recommended-packages` (it then sets `test-src-reg3` to
`reg-plot-latin1.R` alone and `test-src-sloppy-b` to nothing):

| Set | Files |
|---|---|
| `test-src-1` | 16 (`test-src-strict-1`, 10, and `test-src-sloppy-a`, 6) |
| `test-src-dt` | 4 |
| `test-src-reg-1` | 20 |
| `test-src-reg-enc`, `test-src-reg3` | 1 each |
| `test-src-isas`, `test-src-primitive`, `test-src-random`, `test-src-tz`, `test-src-cond` | 1 each |
| `test-src-regexp` | 2 |

That is 49 files. `isas-tests.R` is not in the tarball: the host R makes
it from `isas-tests.Rin`, as the `.Rin.R` rule of `Makefile.common` does.
25 of the 49 have a `.Rout.save`. The compare rule of each file is the one
`make check` gives it: 32 files are run with `RVAL_IF_DIFF=1` (the strict
set, `test-src-reg`, `isas`, `random`), where a difference from the
`.Rout.save` fails; 15 with `RVAL_IF_DIFF=0` (the sloppy sets, dates,
`reg3`, `reg-enc`, primitives, conditions, time zone), where only the exit
status fails and a difference is recorded as a note; the two regexp files
on status alone. `select.py` of `nonos_r` in `tools` reads the sets and rules from
the `Makefile.common` and `Makefile.in` of the pinned tarball, not from a
copy, and refuses a `cases.txt` that differs from them.

Fourteen more files are skip lines, each with its reason: `internet.R`,
`internet2.R`, `libcurl.R`, `download.file.R`, `sockets.R` and
`CRANtools.R` (the network: `r-test` holds no network capability),
`reg-large.R` (memory past what the capsule is given), `no-segfault.R`
(hours on the build machine), `misc-devel.R`, `demos.R` and `demos2.R`
(graphics devices the build leaves out), `reg-tests-3.R`,
`reg-examples3.R` and `eval-etc-2.R` (the recommended packages).

## Files that start a program

Five of the 49 start a program by their own code: `reg-tests-1a.R`
(`system("cat ...")`, line 1862 of the file), `reg-tests-1c.R` (`system`,
`pipe("ls /")`), `reg-tests-1e.R` (`system("chown ...")`),
`reg-examples1.R` (`lsof` by `system` in the example of `Sys.getpid`, and
the pager of R) and
`reg-packages.R` (`R CMD build` and `cp -R` by `system`, lines 77 and
156). r-test holds no ProcessSpawn, so on NONOS the port of how R starts a
program ([the R1 page](native-runtimes-r-unit.md)) answers each start as
status 127; on Linux a real `cat` runs. No reference can stand for that,
so the five are skip lines with that reason.

On Linux R itself starts two programs in every process that loads
`utils`: `Sys.which("uname")` runs `which`, and `.osVersion` runs
`uname -a` when that finds `uname`, both through `/bin/sh`
(`utils/R/sessionInfo.R` of the release, lines 21 to 27). With the port, the end of R starts no `rm`. To find any
other start, also through R code a file calls (such as `Sys.timezone`,
which runs `timedatectl` where systemd runs), `test/run.sh` runs the Linux
reference under `strace -f -s 256 -e
trace=clone,clone3,fork,vfork,execve,execveat`: R is built
`--disable-openmp` and starts no thread, and the host R carries the same
port. `nonos_r.starts` of `tools` reads each trace: every successful exec
but the first must be one of the four argument vectors of
`test/starts.allowed` (`sh -c` of `which 'uname'`, `which uname`, `sh -c`
of `uname -a`, `uname -a`), and every process made must run a program. A
run line during which any other start is seen fails `run.sh`; the file
becomes a skip with that reason. On NONOS the start of `which` is refused
and reads as status 127, and no `uname` follows, as `test/port.sh` shows
on the build machine with every start refused; the NONOS run alone
confirms it.

## One case, one process

Each `.Rout.save` is the transcript of a separate R: the banner, then
every input line echoed after its prompt, as `R --vanilla < FILE` writes
it. R cannot be started twice in one process, and options, the random
seed, the time zone and the locale of one file would reach the next. So
`r-test resume` runs at most one file:

1. Read the place (`/tmp/r-test.at`). If the last file has an end record
   and no verdict, give the verdict (below) in this fresh process first.
   If it has no end record, it ended the process another way: `CRASH`.
2. Write `SKIP` for skip lines up to the next run line, then `RUN`.
3. Set what `tests/Makefile.in` sets: `R_LIBS_USER=NULL`,
   `R_DEFAULT_PACKAGES=` empty, `SRCDIR`, `LANGUAGE=en` and `LC_ALL=C`
   (not for the three files `Makefile.common` runs with `R2`:
   `reg-encodings.R`, `utf8-regex.R`, `PCRE.R`). The working directory is
   the test directory of the pack; standard input is the file, standard
   output and error one `.Rout` under `/tmp/r-test`.
4. `embed.c`: `Rf_initEmbeddedR` with `R --vanilla`, `R_Interactive`
   false, then `run_Rmainloop`: R reads the file from standard input and
   echoes it, the transcript `R < FILE` writes.
5. `end.c` sets `ptr_R_CleanUp` of `Rinterface.h`, which R calls at the
   end of input, at `q()` or `quit()` anywhere in the file, and after an
   error at top level (status 1). It writes the end record (the status) to
   the place file, then ends the process with that status, as R does.

`q()` and `quit()` stand at top level in `PCRE.R`, `utf8-regex.R`,
`reg-encodings.R`, `reg-plot-latin1.R` and `reg-packages.R`; under this
runner each ends only its own case, as it ends only its own R under
`make check`.

The verdict, in the next process: `PASS` when the status is 0 and, for
a file with a `.Rout.save` and `RVAL_IF_DIFF=1`, `tools::Rdiff(OUT,
SAVE)` with `useDiff = FALSE` (R code alone, no `diff` program) finds no
difference; that function drops the banner and the addresses the release
says differ from run to run. Otherwise `FAIL` with the status or the first
differing line. A run with nothing left gives the last verdict and
`SUMMARY`. There is no time limit of a case: NONOS has no `alarm`; the
Ctrl-C before each round of the steps file stops a file that hangs, and
the next resume records `CRASH`.

## The steps file

One `r-test resume` a round, so the steps file has one round for each run
line and one for the `SUMMARY`, each with the wait the Linux reference
measured for that file, as `userland/nonos_haskell/test/haskell-test.steps`
sets its rounds from its reference.
