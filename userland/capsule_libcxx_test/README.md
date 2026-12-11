# capsule_libcxx_test

The libc++ tests of its containers (`libcxx/test/std/containers`, LLVM 21.1.8, the release
`userland/nonos_libcxx/build.sh` pins), built against libc++ on the NONOS C library as one
program. This directory holds only the capsule declaration; the runner and its build are
`userland/nonos_libcxx/test`. It is the evidence of what C++ containers do on a booted NONOS.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY := 1` in `Capsule.mk`
keeps it out of every release signing: only the seal of a development image
(`tools/nonos-dev-image`) signs it, with the throwaway keys of that image, and the kernel names
it only with `nonos-dev-attest` and `nonos-capsule-libcxx-test` (`tools/nix/config.nix` refuses
the feature outside a development image).

`userland/nonos_libcxx/build.sh` builds libc++, then `ONLY=std/containers
userland/nonos_libcxx/test/build-libcxx-test.sh` compiles each container test its lit directives
admit and links them into one program around `userland/nonos_musl/test/runner.c`, the runner of
libc-test. It runs each test in a thread of its own, in batches, and prints one
`RUN`/`PASS`/`FAIL`/`CRASH`/`SKIP`/`TIMEOUT` line per test and a `SUMMARY` line at the end. The
result is `target/upstream-libcxx-test/bin/libcxx-test`, which `CAPSULE_PREBUILT_BIN` hands to
`nonos-mk/capsule.mk`.

A test that ends the process ends the run; `libcxx-test resume` starts after the last test that
reported. The runner keeps its place in `/tmp/libcxx-test.at`, apart from the mark of libc-test.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the place the runner keeps.
- `0x100` Debug, optional: lets the result lines reach the serial console, where a boot lane
  reads them. Nothing fails without it.

No network and no process spawn: no container test needs either.

Endpoints: service `service:5222:tool.libcxx-test`, reply
`reply:5223:endpoint.tool.libcxx-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `libcxx-test` (or `libcxx-test resume`, or
`libcxx-test N` to start at test N), with its output on the Terminal and, with Debug, on serial.

## State and privacy

The place of the runner in the run is the only state it keeps, a small file in the store. It holds no
device, graphics or key authority.

## Build and test

- `make target/upstream-libcxx-test/bin/libcxx-test`, or the Nix build of a development image
  with `nonos-capsule-libcxx-test` (`upstream.libcxx-test` in `tools/nix/capsules.nix`).
- On the host, the same `build-libcxx-test.sh` with `TEST_CXX` and `TEST_CC` set to the host
  compilers and a libc++ of the same release, `ONLY=std/containers`, run to its summary with
  `resume` after each batch: the baseline that tells the failures of a test itself from the NONOS ones.
- On NONOS, `tools/nonos-drive --steps userland/nonos_libcxx/test/libcxx-test.steps`: setup and
  12 rounds of about 8 minutes in one boot. Where the run needs more, `cd tools && python3 -m
  nonos_libc_compare.rounds next SERIAL...` prints the test the next boot starts at, and
  `python3 -m nonos_libc_compare.rounds steps --suite libcxx-test --from N --rounds R` writes
  its steps.
- Against Linux: `cd tools && python3 -m nonos_libc_compare --suite libcxx-test LINUX_LOG
  NONOS_LOG`. Its first line is the count (NONOS passes, Linux passes, both, and the tests that
  pass on Linux and not on NONOS); the lines after name each such test with its NONOS verdict.

## Not done yet

- Only `std/containers` is in this capsule; the rest of the libc++ tests build with the same
  script and other `ONLY` patterns.
- A test that hangs on the main thread of the process cannot be stopped by the runner; the Ctrl-C of the
  boot lane ends it and the next round resumes past it.
