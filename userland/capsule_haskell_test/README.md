# capsule_haskell_test

Chosen tests of the testsuite of the GHC release on a booted NONOS:
`haskell-test`, 210 tests of four `should_run` directories of
`testsuite/tests` of the pinned release (`userland/nonos_haskell`), each
compiled ahead on the build machine by the GHC cross compiler for the
NONOS C library and linked into one program with the threaded runtime,
its runner and the expected outputs carried inside, built by
`userland/nonos_haskell/suite/build.sh` and run by
`userland/nonos_haskell/suite/runner.c`. This directory holds the capsule
declaration; the build, the runner and their checks are in
`userland/nonos_haskell`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-haskell-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/haskell-test` and runs one
test a case, in the order of `userland/nonos_haskell/suite/cases.txt`, as
the testsuite runs a test program: its standard input empty, its standard
output and error into `/tmp/haskell-test/haskell-test.out`, which the next
case writes over. A case passes when it ends with 0 and that output is,
byte for byte, its expected output, both read as lines as the testsuite
reads them. The records go to the Terminal:
`RUN N NAME`, then `PASS NAME` or `FAIL NAME (WHY)`, a `CRASH NAME` for a
case that ended the process or was stopped, `BATCH` where a batch of about
240 s stops, and a final `SUMMARY total 353 pass ... fail ... crash ...
timeout 0 skip 143`. A case the runner could not set up or read back fails
with the reason, as does a run whose place file under `/tmp` cannot be
written: a broken system under test is never a skip. The 143 tests the list
leaves out are skips with their reason on the first run.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap, and the threads each
  capability, the tick and each OS thread of the runtime is.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried
  expected outputs, the output of a case and the runner place under `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: the tests that start a process or read
the files of their test directory are among the skips.

Endpoints: service `service:5272:tool.haskell-test`, reply
`reply:5273:endpoint.tool.haskell-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `haskell-test` (from
the first case), `haskell-test N` (from case N) or `haskell-test resume`
(from `/tmp/haskell-test.at`), with its records on the Terminal and, with
Debug, on serial.

## State and privacy

`/tmp/haskell-test` holds the carried files and the output of the last
case, `/tmp/haskell-test.at` the place and counts of the run, and
`/tmp/haskell-test.done` marks a finished run in this boot; all live in
`/tmp` and go with the boot. It holds no device, graphics or key
authority.

## Build and test

- `make target/upstream-haskell-test/bin/haskell-test`, or the Nix build of
  a development image with `nonos-capsule-haskell-test`
  (`upstream.haskell-test`, `tools/nix/haskell-test.nix`).
- On the build machine: `userland/nonos_haskell/test/run.sh` checks the
  programs and runs hello and the suite on the stock musl, and
  `userland/nonos_haskell/suite/host.sh` writes the Linux reference,
  `userland/nonos_haskell/test/haskell-test.expected`:
  `SUMMARY total 353 pass 210 fail 0 crash 0 timeout 0 skip 143`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_haskell/test/haskell-test.steps`:
  setup, then 4 rounds of `haskell-test resume`. `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite haskell` holds the NONOS
  verdicts against the Linux ones by name.

## Not done yet

- No booted run yet.
- `haskell-test` is not run under the call probe: the probe refuses the
  clone call a pthread of the stock musl makes, and every threaded program
  starts pthreads. `hello`, linked without the tick, runs under it with no
  call refused (`userland/nonos_haskell/test/run.sh`).
