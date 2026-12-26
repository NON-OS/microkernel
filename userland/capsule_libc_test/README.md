# capsule_libc_test

libc-test (repo.or.cz/libc-test.git, pinned in `tools/nix/capsules.nix`), the conformance suite
musl is held to, built against the NONOS C library (`userland/nonos_musl`) as one program. This
directory holds only the capsule declaration; the runner and its build are
`userland/nonos_musl/test`. It is the evidence of what the C library does on a booted NONOS.

## Role

A development tool capsule. `userland/nonos_musl/test/build-libc-test.sh` compiles every libc-test
functional and regression test with the NONOS compiler driver and links them into one program
around `userland/nonos_musl/test/runner.c`, which runs each test in a thread of its own, in
batches, and prints one `RUN`/`PASS`/`FAIL`/`CRASH`/`SKIP`/`TIMEOUT` line per test and a
`SUMMARY` line at the end. A test known to fail on NONOS runs as the rest do and is listed
first as `KNOWN` with why (`build-libc-test.sh`): `vfork`, as NONOS has no fork, and `popen`, whose
shell would signal its parent. The result is `target/upstream-libc-test/bin/libc-test`, which
`CAPSULE_PREBUILT_BIN` in `Capsule.mk` hands to `nonos-mk/capsule.mk`.

A test that ends the process ends the run; `libc-test resume` starts after the last test that
reported. The runner keeps its place in the store, so a boot lane resumes it round after round
(`userland/nonos_musl/test/libc-test.steps`). A test that fills memory, address space or
descriptors and keeps them (`malloc-oom`, `malloc-brk-fail`, `pthread_create-oom`, `setenv-oom`,
`daemon-failure`) ends its batch, so the tests after it start in a fresh process with the memory
given back; the runner holds 1 MiB back while such a test runs, to write its mark after. A known
failure ends its batch the same way.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x5D`, `CAPSULE_OPTIONAL_CAPS := 0x100000000100`,
`CAPSULE_CAPS_CEILING := 0x10000000015D`, and on a development image alone
`CAPSULE_DEV_OPTIONAL_CAPS := 0x4000000000000`:

- `0x01` CoreExec, `0x10` Memory: run, and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the file tests and the place of the runner.
- `0x04` Network: the socket tests, over net.sockets (MkIpc calls through the C library).
- `0x100` Debug, optional: lets the result lines reach the serial console, where a boot lane
  reads them. Nothing fails without it.
- `1 << 44` ProcessSpawn, optional: `functional/spawn` starts `echo` (`userland/capsule_echo`)
  with `posix_spawnp`. Without it that test fails with EPERM, and nothing else.
- `1 << 50` ThreadRedirect, development image only: `functional/pthread_cancel` cancels a thread that spins
  without a call, through MkThreadRedirect (ADR 0002, `overlay/src/nonos/cancel_async.c` in
  userland/nonos_musl). Without it cancellation stays deferred and that case fails, and nothing else.

Endpoints: service `service:5214:tool.libc-test`, reply `reply:5215:endpoint.tool.libc-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `libc-test` (or `libc-test resume`), with
its output on the Terminal and, with Debug, on serial.

## State and privacy

The place of the runner in the run is the only state it keeps, a small file in the store. The tests
create and remove their own temporary files. It holds no device, graphics or key authority.

## Build and test

- `make target/upstream-libc-test/bin/libc-test`, or the Nix build of the dev image.
- On the host, `userland/nonos_musl/test/run-host.sh` runs a runner built against stock musl to
  the end, resuming as the boot lane does: the baseline that tells the failures of a test from
  those of the NONOS library. The runner for it is built with the host-cc of
  `userland/nonos_lua/test/host-musl.sh MUSL`: `LIBC_TEST_CC=MUSL/host-cc OBJCOPY=llvm-objcopy bash
  userland/nonos_musl/test/build-libc-test.sh LIBC_TEST OUT`. host-cc finds every `-l` in that musl
  or a `-L` directory of the caller and fails the link on any other ([`userland/nonos_lua/test/host-musl.sh:50`](../nonos_lua/test/host-musl.sh#L50 "lib")),
  so `-lm` never reaches the libm of glibc; `userland/nonos_lua/test/check-host-cc.sh MUSL` holds it to that.
- On NONOS, `tools/nonos-drive --steps userland/nonos_musl/test/libc-test.steps`: setup and 31
  rounds of about 8 minutes in one boot. Where a boot must be shorter, the run goes in boots of
  fewer rounds, each from a new disk: `cd tools && python3 -m nonos_libc_compare.rounds steps
  --from N --rounds R` writes the steps of one boot, whose first round starts the runner at test
  N, and `python3 -m nonos_libc_compare.rounds next SERIAL...` reads the boots so far and prints
  the N of the next boot, or `done`. Setup takes about 25 minutes, so 11 rounds fit 2 hours. A
  test begun and not finished when a boot ends is left without a verdict, and the next boot
  starts past it. The serial logs of all the boots, joined in order, are the NONOS log below.
- The tests of NONOS itself come first, from `userland/nonos_musl/test/nonos`: `nonos/main_stack`
  runs on the main thread, reads its stack with `pthread_getattr_np`, prints it, checks on NONOS
  that it is the stack the kernel maps (`overlay/src/nonos/main_stack.h`) and writes frames down to
  within one page of its low end; `nonos/thread_stack` does the same on a thread made with 256 KiB.
  `tools/nonos-drive --steps userland/nonos_musl/test/main-stack.steps` runs these two alone, by
  `libc-test 0`. `userland/nonos_musl/test/check-nonos-tests.sh LIBC_TEST_CHECKOUT` holds the build
  to listing them first and runs both against the C library of the host, and against the answer
  the NONOS library gave before its fix, one page in its data, which must fail.
  The Linux baseline runs them too; there the bounds differ and only the call and the written
  range count, so the comparison reads them as any other test.
- Against Linux: `cd tools && python3 -m nonos_libc_compare LINUX_LOG NONOS_LOG` reads the
  host baseline and the booted serial log test by test. Its first line is the count of the row (NONOS
  passes, Linux passes, both, and the tests that pass on Linux and not on NONOS); the lines after
  name each such test with its NONOS verdict. `--json` gives the whole comparison.

## Failures Linux shares

The tests stock musl fails on Linux under this runner fail on NONOS too, and none is a NONOS gap:

- the runner answers `fork` and the `exec` family ENOSYS on both
  (`userland/nonos_musl/test/runner_stubs.h`): `ipc_msg`, `ipc_sem`, `ipc_shm`, `daemon-failure`,
  `execle-env`, `fflush-exit`, `pthread_exit-dtor` and `raise-race`, and `wordexp`, which musl
  runs through `/bin/sh`;
- the runner sets only the soft limit, so it can restore it after the case
  (`userland/nonos_musl/test/runner_session.h`): `rlimit-open-files`;
- musl itself: `regex-backref-oob` and `regexec-backref` (its regex engine), and the precision of
  `expl`, `fmaf`, `fmal`, `powf` and `powl`.

## Not done yet

- A test that hangs on the main thread of the process cannot be stopped by the runner: the kernel has
  no group exit yet. The boot lane Ctrl-C ends it and the next round resumes past it.
