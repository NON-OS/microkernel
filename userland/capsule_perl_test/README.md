# capsule_perl_test

Chosen files of the Perl test suite on a booted NONOS, on the perl built for
the NONOS C library: `perl-test`, the perl of the pinned release
(`userland/nonos_perl`) with 177 files of `t/op`, `t/re` and `t/uni`, the
library they load and its runner carried inside, built by
`userland/nonos_perl/suite/build.sh` and run by
`userland/nonos_perl/suite/runner.c`. This directory holds the capsule
declaration; the build, the runner and their checks are in
`userland/nonos_perl`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-perl-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/perl-test` and runs one
file of `t/` a case, in the order of `userland/nonos_perl/suite/cases.txt`,
each as `perl -I../lib FILE` runs it from `t/`, in a perl interpreter of
its own made and freed in the one process: a Perl program on NONOS starts
no program, as there is no fork. What a file prints goes to
`/tmp/perl-test/perl-test.out`, which the next case writes over; the
records go to the Terminal: `RUN N NAME`, then `PASS NAME (N tests)`,
`FAIL NAME (WHY)` or `SKIP NAME: WHY`, a `CRASH NAME` for a file that
ended the process or was stopped, `BATCH` where a batch of about 240 s
stops, and a final `SUMMARY total 202 pass ... fail ... crash ... timeout
0 skip ...`. A file is a pass only when its perl ended with 0 and every
test of its plan is ok; a file that plans no test is a skip with its
reason, never a pass. A file the runner could not start (no memory for its
perl, its output or input file not opened, `t/` not entered) fails with
the reason, as does a run whose place file under `/tmp` cannot be
written: a broken system under test is never a skip. The 25 files the list
leaves out are skips with their reason on the first run.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried files,
  the output of a case and the runner place under `/tmp`, and the files the
  tests make there.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn.

Endpoints: service `service:5250:tool.perl-test`, reply
`reply:5251:endpoint.tool.perl-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `perl-test` (from the
first case), `perl-test N` (from case N) or `perl-test resume` (from
`/tmp/perl-test.at`), with its records on the Terminal and, with Debug, on
serial.

## State and privacy

`/tmp/perl-test` holds the carried files and the output of the last case,
`/tmp/perl-test.at` the place and counts of the run, and
`/tmp/perl-test.done` marks a finished run in this boot; all live in
`/tmp` and go with the boot. The files the tests make are their own. It
holds no device, graphics or key authority.

## Build and test

- `make target/upstream-perl-test/bin/perl-test`, or the Nix build of a
  development image with `nonos-capsule-perl-test` (`upstream.perl-test` in
  `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_perl/suite/check.sh` holds the
  runner to its fixture, and `userland/nonos_perl/suite/host.sh` writes the
  Linux reference, `userland/nonos_perl/test/perl-test.expected`: `SUMMARY
  total 202 pass 177 fail 0 crash 0 timeout 0 skip 25`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_perl/test/perl-test.steps`:
  setup, then 6 rounds of `perl-test resume`. `python3 -m nonos_libc_compare
  LINUX_LOG SERIAL_LOG --suite perl` holds the NONOS verdicts against the
  Linux ones by name.

## Not done yet

- Booted on 2026-12-15: total 202, pass 177, fail 0, skip 25, the same
  as Linux ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- The aarch64 program is not built.
- Under the call probe on the build machine (`PERL_TEST_PROBE=1
  userland/nonos_perl/suite/host.sh`) no call is left without a case and
  `fork` and `mremap` are refused on the way. `op/hash-rt85026.t` skips
  itself when the hash seed of the run gives no chain of two; that seed is
  random, so the file may be a skip on one run and a pass on the next. The
  probe proves nothing about a booted run.
