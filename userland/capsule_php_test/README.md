# capsule_php_test

Chosen tests of the PHP source tree on a booted NONOS, on the PHP built for
the NONOS C library: `php-test`, the PHP of the pinned release
(`userland/nonos_php`) with 6936 `.phpt` tests of `Zend/tests` and
`ext/standard/tests`, the files they read and its runner carried inside,
built by `userland/nonos_php/suite/build.sh` and run by
`userland/nonos_php/suite/runner.c`. This directory holds the capsule
declaration; the build, the runner and their checks are in
`userland/nonos_php`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-php-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/php-test` and runs one
`.phpt` a case, in the order of `userland/nonos_php/suite/cases.txt`, as
run-tests.php runs it: `SKIPIF`, `FILE` and `CLEAN`, each script in a PHP
engine of its own started with the settings of the test, in the one
process: a PHP program on NONOS starts no program, as there is no fork.
What a script prints goes to `/tmp/php-test/php-test.out`, which the next
script writes over; the records go to the Terminal: `RUN N NAME`, then
`PASS NAME`, `FAIL NAME (WHY)` or `SKIP NAME: WHY`, a `CRASH NAME` for a
case that ended the process or was stopped, `BATCH` where a batch of about
1080 s stops, and a final `SUMMARY total 7120 pass ... fail ... crash ...
timeout 0 skip ...`. A case is a pass only when its output, trimmed,
equals the expectation or matches its pattern whole; a case its `SKIPIF`
skips is a skip with its reason, never a pass. A case the runner could not
start (a script not written, the engine not started, the output not read
back) fails with the reason, as does a run whose place file under `/tmp`
cannot be written: a broken system under test is never a skip. The 184
tests the list leaves out are skips with their reason on the first run.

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

Endpoints: service `service:5252:tool.php-test`, reply
`reply:5253:endpoint.tool.php-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `php-test` (from the
first case), `php-test N` (from case N) or `php-test resume` (from
`/tmp/php-test.at`), with its records on the Terminal and, with Debug, on
serial.

## State and privacy

`/tmp/php-test` holds the carried files and the output of the last
script, `/tmp/php-test.at` the place and counts of the run, and
`/tmp/php-test.done` marks a finished run in this boot; all live in `/tmp`
and go with the boot. The files the tests make are their own. It holds no
device, graphics or key authority.

## Build and test

- `make target/upstream-php-test/bin/php-test`, or the Nix build of a
  development image with `nonos-capsule-php-test` (`upstream.php-test` in
  `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_php/suite/check.sh` holds the
  runner to its fixture, and `userland/nonos_php/suite/host.sh` writes the
  Linux reference, `userland/nonos_php/test/php-test.expected`: `SUMMARY
  total 7120 pass 6840 fail 0 crash 0 timeout 0 skip 280`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_php/test/php-test.steps`:
  setup, then 6 rounds of `php-test resume`. `python3 -m nonos_libc_compare
  LINUX_LOG SERIAL_LOG --suite php` holds the NONOS verdicts against the
  Linux ones by name.

## Not done yet

- The booted run of source tree `bcdd5b5080746876055cc703962d020afd4b2cee` (image sha256
  `92044a0c24f98da72d8aabd3df37ada72302af01ac27dc67cdcd72c10586200e`, KVM with 8 CPUs and 8 GB, serial log
  sha256 `bbf017f58aaefbfde94b0e539f3277c6a0822def2611c60d4451db3ad7317f3c`) gives total 7120, pass 6840,
  fail 0, crash 0, timeout 0, skip 280, every case reached in one boot: the same as Linux. No row gates a
  booted run. The image of 2026-12-15 had no room for the suite under `/tmp/php-test`
  ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- The aarch64 program is built and checked as a file, not run.
- Under the call probe on the build machine (`PHP_TEST_PROBE=1
  userland/nonos_php/suite/host.sh`) no call is left without a case and
  file `mmap` and `mremap` are refused on the way, with the same records.
  The probe proves nothing about a booted run.
- `Zend/tests/gh18572` relies on the default stack limit of the engine,
  which takes the stack as 8 MiB where `/proc/self/maps` does not give it;
  the NONOS user stack is 2 MiB, so on NONOS that case may crash where
  Linux passes (`userland/nonos_php/calls.md`).
