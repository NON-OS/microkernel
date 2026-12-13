# capsule_zig_test

Zig std on a booted NONOS, through the NONOS C library: `src/zig_test.zig` and `src/cases.zig`,
built by `nonos-zig` (`userland/nonos_zig`) with the pinned Zig release. This directory holds the
capsule declaration and the program; the toolchain and its checks on the build machine are
`userland/nonos_zig`. It is the evidence of what Zig std does on a booted NONOS.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY := 1` in `Capsule.mk`
keeps it out of every release signing: only the seal of a development image
(`tools/nonos-dev-image`) signs it, with the throwaway keys of that image, and the kernel names
it only with `nonos-dev-attest` and `nonos-capsule-zig-test` (`tools/nix/config.nix` refuses
the feature outside a development image).

The program runs seven checks and prints one `PASS NAME` or `FAIL NAME` line each, then
`zig-test: N/7`; the exit status is 0 only when all seven pass (`src/zig_test.expected`):

- `alloc`: the std allocator over the C library heap.
- `file`: a file written, read back and removed under `/tmp`.
- `length`: the length and kind of that file, which Zig std asks of statx.
- `thread`: a std thread joined, with its result.
- `clock`: the monotonic clock in order, and a wall clock after 1970.
- `args`: the program name comes first among the arguments.
- `environ`: the environment map std builds at start takes a name and gives it back.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap and a thread.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the file under `/tmp`.
- `0x100` Debug, optional: lets the result lines reach the serial console, where a boot lane
  reads them. Nothing fails without it.

No network and no process spawn.

Endpoints: service `service:5224:tool.zig-test`, reply `reply:5225:endpoint.tool.zig-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `zig-test`, with its output on the
Terminal and, with Debug, on serial.

## State and privacy

None kept: the one file it writes under `/tmp` is removed before it ends. It holds no device,
graphics or key authority.

## Build and test

- `make target/upstream-zig-test/bin/zig-test` (with `NONOS_USER_TARGET=aarch64-nonos-user`,
  `target/upstream-zig-test-aarch64/bin/zig-test`), or the Nix build of a development image with
  `nonos-capsule-zig-test` (`upstream.zig-test` in `tools/nix/capsules.nix`).
- On the build machine, the same program with the pinned Zig for the host prints
  `src/zig_test.expected`, and `userland/nonos_zig/test/run.sh` checks the toolchain.
- On NONOS, `tools/nonos-drive --steps userland/nonos_zig/test/zig-test.steps`: setup, then one
  run, waiting for `zig-test: 7/7` in serial.

## Not done yet

- The Nix build (`upstream.zig-test`) builds for x86_64 only; aarch64 is built with make.
- `length` is a prediction until a booted run shows it: Zig std refuses a statx answer whose mask
  lacks the change time, which the NONOS C library names for a regular file
  (`userland/nonos_musl/overlay/src/nonos/statx.c`); the host test `statx_fresh`
  (`userland/nonos_musl/test/fake/statx_tests.c`) asks as Zig std asks.
