# capsule_ocaml_test

Chosen tests of the testsuite of the OCaml release on a booted NONOS:
`ocaml-test`, 285 tests of `testsuite/tests` of the pinned release
(`userland/nonos_ocaml`), each compiled ahead on the build machine by the
cross `ocamlopt` for the NONOS C library and linked into one program with
the OCaml runtime, the systhreads library, its runner and the reference
outputs carried inside, built by `userland/nonos_ocaml/suite/build.sh` and
run by `userland/nonos_ocaml/suite/runner.c`. This directory holds the
capsule declaration; the build, the runner and their checks are in
`userland/nonos_ocaml`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-ocaml-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/ocaml-test` and runs one
test a case, in the order of `userland/nonos_ocaml/suite/cases.txt`, as
ocamltest runs a test program: its standard input empty, its standard
output and error into `/tmp/ocaml-test/ocaml-test.out`, which the next case
writes over. A case passes when it ends with 0 and that output is, byte for
byte, its reference file. The records go to the Terminal: `RUN N NAME`,
then `PASS NAME` or `FAIL NAME (WHY)`, a `CRASH NAME` for a case that ended
the process or was stopped, `BATCH` where a batch of about 240 s stops, and
a final `SUMMARY total 411 pass ... fail ... crash ... timeout 0 skip 126`.
A case the runner could not set up or read back fails with the reason, as
does a run whose place file under `/tmp` cannot be written: a broken system
under test is never a skip. The 126 tests the list leaves out are skips
with their reason on the first run.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap, and the threads each
  domain and each systhread of a case is.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried
  references, the output of a case and the runner place under `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: the tests that start a process or open
the files of their test directory are among the skips.

Endpoints: service `service:5254:tool.ocaml-test`, reply
`reply:5255:endpoint.tool.ocaml-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `ocaml-test` (from the
first case), `ocaml-test N` (from case N) or `ocaml-test resume` (from
`/tmp/ocaml-test.at`), with its records on the Terminal and, with Debug,
on serial.

## State and privacy

`/tmp/ocaml-test` holds the carried files and the output of the last case,
`/tmp/ocaml-test.at` the place and counts of the run, and
`/tmp/ocaml-test.done` marks a finished run in this boot; all live in
`/tmp` and go with the boot. It holds no device, graphics or key
authority.

## Build and test

- `make target/upstream-ocaml-test/bin/ocaml-test`, or the Nix build of a
  development image with `nonos-capsule-ocaml-test` (`upstream.ocaml-test`
  in `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_ocaml/test/run.sh` checks the
  programs and runs the suite, and `userland/nonos_ocaml/suite/host.sh`
  writes the Linux reference, `userland/nonos_ocaml/test/ocaml-test.expected`:
  `SUMMARY total 411 pass 285 fail 0 crash 0 timeout 0 skip 126`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_ocaml/test/ocaml-test.steps`:
  setup, then 4 rounds of `ocaml-test resume`. `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite ocaml` holds the NONOS
  verdicts against the Linux ones by name.

## Not done yet

- Booted on 2026-12-15 over four boots: 411 cases, pass 280, fail 2,
  3 hung, skip 126, against pass 285 and skip 126 on Linux
  ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- A boot of 2026-12-22 at `5a0233214c` ran `parallel/join.ml` (case 243)
  and `weak-ephe-final/weaktest_par_load.ml` (case 284) five times each:
  all 10 rounds pass, with no segfault or panic in the log. QEMU with KVM,
  8 cores, 8 GB; image sha256
  `7edb54fa241cab77db6335e488abc9dfa7e7793ae3e5203832246dffef867708`,
  serial log sha256
  `c58e488d589dca94a921cb581cc7db88af79799c835b7c8a837b9238f728e96c`.
- The aarch64 program is built and checked as a file, not run.
- Under the call probe on the build machine (`OCAML_TEST_PROBE=1
  userland/nonos_ocaml/suite/host.sh`) no call is left without a case; the
  31 cases that start a domain or a thread fail there, as the probe refuses
  the clone call of the stock musl, which the NONOS C library never makes
  (`userland/nonos_ocaml/test/host.sh` says why). How they end on NONOS is
  for the booted run to show.
