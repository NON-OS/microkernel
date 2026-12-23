# capsule_zig_std

The Zig std test suite on a booted NONOS, through the NONOS C library: every test of
`lib/std/std.zig` in the pinned Zig source release (0.17.1), built as one program by
`userland/nonos_zig/std/build.sh` and run by its own runner, `userland/nonos_zig/std/runner.zig`.
This directory holds the capsule declaration; the build, the runner and their checks are
`userland/nonos_zig/std`. A booted run of it shows what the upstream Zig std suite does on NONOS.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY := 1` in `Capsule.mk`
keeps it out of every release signing: only the seal of a development image
(`tools/nonos-dev-image`) signs it, with the throwaway keys of that image, and the kernel names
it only with `nonos-dev-attest` and `nonos-capsule-zig-std` (`tools/nix/config.nix` refuses
the feature outside a development image).

The runner runs the tests in order, each set up as the Zig runner sets it up (a leak-checking
allocator, the test I/O and environment), and prints records in the shape of the libc-test
runner: `RUN N NAME`, then `PASS NAME`, `FAIL NAME (WHY)` or `SKIP NAME`, a `CRASH NAME` for a
test that ended the process or was stopped, `BATCH` where a batch of about 240 s stops, and a
final `SUMMARY total ... pass ... fail ... crash ... timeout 0 skip ...`. A name is printed with
each space and colon replaced by `_`. A test that leaks memory or logs an error fails, as it
does under the Zig runner.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x5D`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x15D`:

- `0x01` CoreExec, `0x10` Memory: run, the heap and the threads the tests start.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the runner place under `/tmp`, the
  files the tests make and `/tmp/zig-std`, the directory they run in.
- `0x04` Network: the `Io.net` tests, over loopback sockets of net.sockets (MkIpc calls
  through the C library). Zig resolves names itself over those sockets; net.dns is listed
  because the C library it links names it (`nonos-ci/ipc_peers.py`).
- `0x100` Debug, optional: lets the records reach the serial console, where a boot lane reads
  them. Nothing fails without it.

No process spawn.

Endpoints: service `service:5226:tool.zig-std`, reply `reply:5227:endpoint.tool.zig-std.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `zig-std` (from the first test),
`zig-std N` (from test N) or `zig-std resume` (from `/tmp/zig-std.at`), with its output on
the Terminal and, with Debug, on serial.

## State and privacy

`/tmp/zig-std.at` holds the place and counts of the run and `/tmp/zig-std.done` marks a finished
run in this boot; both live in `/tmp` and go with the boot. The files the tests make are their
own: `std.testing.tmpDir` makes each temporary directory under `.zig-cache/tmp` of the working
directory, which is `/` for a tool the Terminal starts (no start header, so the C library keeps
its `/`), and a test removes its own as it ends. It holds no device, graphics or key authority.

## Build and test

- `make target/upstream-zig-std/bin/zig-std`, or the Nix build of a development image with
  `nonos-capsule-zig-std` (`upstream.zig-std` in `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_zig/std/check.sh ZIG ZIG_LIB` checks the runner, and
  `userland/nonos_zig/std/build.sh OUT linux` builds the same suite for Linux, the reference.
  At this release the Linux run gives `SUMMARY total 3406 pass 3374 fail 0 crash 0 timeout 0
  skip 32`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_zig/std/zig-std.steps`: setup, then 8
  rounds of `zig-std resume`. `python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite
  zig-std` holds the NONOS verdicts against the Linux ones by name.

## Not done yet

- Booted on 2026-12-15: cases 0 to 314 all pass but 2 that hung; the run
  from case 315 is not finished ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- A boot of 2026-12-21 at `5a0233214c` (QEMU with KVM, 8 cores, 8 GB; image
  sha256 `7edb54fa241cab77db6335e488abc9dfa7e7793ae3e5203832246dffef867708`,
  serial log sha256 `1ba74e83bc886daa6861d0ec307d0c46a24b0822624f961c86e92ac720e653b3`)
  passes 209 and 314, the two that hung, once each. Cases 315 to 2283 give
  1890 passes and 58 failures, none a crash: 46 in `fs.test`, most on
  symbolic links, which the store refused then; 11 in `Io.net.test`; and
  `getppid`, `futex_v1` and `memfd_create`. The run then hung at 2284,
  `os.linux.test.test.sysinfo`: the C library cleared the 368 bytes of the
  struct of musl in the 112 that Zig passes, as the Linux kernel writes, and
  so wrote over its stack. It now clears only those 112
  ([`sysinfo.c:34`](../nonos_musl/overlay/src/nonos/sysinfo.c#L34 "KERNEL_SYSINFO_SIZE")),
  `FUTEX_WAKE_OP` and `memfd_create` are now answered, `getppid`
  gives the parent the kernel records, the store keeps symbolic links below
  `/tmp`, where the runner now works (`userland/nonos_zig/std/place.zig`),
  and the capsule holds Network. Not yet confirmed by a booted run.
- x86_64 only; the aarch64 suite is not built.
- The suite has not been run over only the calls the NONOS C library answers. The library
  answers ENOSYS to io_uring_setup and futex_waitv (`userland/nonos_musl/README.md`), so the
  tests that need either do not reach a pass; only a booted run can say what the rest do.
