# capsule_r_test

Chosen test files of R 4.6.2 on a booted NONOS: `r-test`, the 43 run lines
of `userland/nonos_r/suite/cases.txt`, files of `tests` of the release run
as `make check` runs them, by R built for the NONOS C library with the base
packages linked in and the runner of `userland/nonos_r/suite` in place of
the main of R, built by `userland/nonos_r/build.sh`. This directory holds
the capsule declaration; the build, the runner and their checks are in
`userland/nonos_r`. This page is for someone building a development image
with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-r-test` (`tools/nix/config.nix`
refuses the feature outside a development image, and
`tools/nonos_seal/store.py` refuses a release seal that names it).

The runner places R_HOME and the test files from
`/toolchains/r-test/r-test.pack`, the bundle `r-test` the seal lays in the
NONOS-TOOLS region (`tools/nonos_seal/test_region.py`), each chunk of it
held by the kernel to the root it baked, under `/tmp/r-test` and runs one file a process, as `R --vanilla
< FILE` runs it under `make check`, with `LC_ALL=C` or, for an R2 line, no
locale set. A file passes when R ends with status 0 and, under the diff
rule, its output is its `.Rout.save` as `tools::Rdiff` reads them; under
the note rule a difference is a note on the PASS. The records go to the
Terminal: `RUN N FILE`, then, from the next process, `PASS FILE` or `FAIL
FILE (WHY)`, a `CRASH FILE` for a file that ended the process another way
or was stopped, a `BATCH` line at the end of each process with its status
and seconds, and a final `SUMMARY total 63 pass ... fail ... crash ...
timeout 0 skip 20`. The 20 skip lines, each with its reason, come on the
first run.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the pack, R_HOME,
  the test files, the output of each file and the place of the run under
  `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn. R starts a program only with
`posix_spawn`, and without ProcessSpawn each start reads as status 127
with no R error (`userland/nonos_r/calls.md`): `utils` loads, and the five
files that start a program by their own code are skip lines.

Endpoints: service `service:5274:tool.r-test`, reply
`reply:5275:endpoint.tool.r-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `r-test` (from the
first case), `r-test N` (from case N) or `r-test resume` (from
`/tmp/r-test.at`), with its records on the Terminal and, with Debug, on
serial. A start past the last case is refused with status 2.

## State and privacy

`/tmp/r-test` holds R_HOME, the test files and the output of each file,
`/tmp/r-test.at` the place and counts of the run, and `/tmp/r-test.done`
marks a finished run in this boot; all live in `/tmp` and go with the
boot. It holds no device, graphics or key authority.

## Build and test

- `make target/upstream-r-test/bin/r-test`, or the Nix build of a
  development image with `nonos-capsule-r-test` (`upstream.r-test`,
  `tools/nix/r-test.nix`).
- On the build machine: `userland/nonos_r/test/run.sh` checks the programs,
  runs the first run line under the call probe, runs `test/port.sh` and
  writes the Linux reference, `userland/nonos_r/test/r-test.expected`:
  `SUMMARY total 63 pass 43 fail 0 crash 0 timeout 0 skip 20`.
  `userland/nonos_r/suite/check.sh` runs the runner on its fixture.
- On NONOS, `tools/nonos-drive --steps userland/nonos_r/test/r-test.steps`:
  setup, then 44 rounds of `r-test resume`. `python3 -m nonos_libc_compare
  LINUX_LOG SERIAL_LOG --suite r` holds the NONOS verdicts against the
  Linux ones by name.

## Not done yet

- No booted run yet.
- The Nix build of `tools/nix/r-test.nix` has not been run; the make build
  of `userland/nonos_r/build.sh` has.
