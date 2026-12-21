# nonos_zig: Zig programs for NONOS

Zig 0.17.1 (`tools/nonos_zig/pins.py`) building native NONOS programs on
the NONOS C library (`userland/nonos_musl`): `nonos-zig` compiles a Zig
program against the C library and links it with `nonos-cc`, into the same
static PIE a C program is. Nothing here runs under the Linux personality.
It builds for x86_64 and aarch64; `nonos-zig` runs on an x86_64 build
machine, and `compiler.sh` builds the compiler itself as an x86_64 NONOS
program ([`compiler.md`](compiler.md)).

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_zig/build.sh target/nonos_zig
target/nonos_zig/nonos-zig app.zig -o app
```

For aarch64, each step takes the machine, and each output has a
directory of its own:

```
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_zig/build.sh target/nonos_zig-aarch64 aarch64
target/nonos_zig-aarch64/nonos-zig app.zig -o app
```

`build.sh` takes the pinned compiler from `python3 -m nonos_zig` (run in
`tools/`), which fetches the release tarball into `target/src-cache`
(`NONOS_SRC_CACHE`), refuses it unless its sha256 is the pinned one, and
unpacks it under `target/zig`. It copies the compiler library into
`$OUT/lib`, applies `std-syscall.patch` (x86_64) and
`std-syscall-aarch64.patch` there with no fuzz, writes
`$OUT/libc.txt`, which names the NONOS sysroot as the C library, and
writes `$OUT/nonos-zig` from `nonos-zig.in`.

## How it runs

Zig std on a Linux target goes to the C library for most of its work when
`-lc` is given: the heap (`std.heap.c_allocator`), files, threads
(`pthread_create`), clocks. Some calls it still makes itself, as raw
Linux system calls: futex waits in `std.Io.Threaded`, `statx`,
`getdents64`, `mprotect`, `close` and others. On NONOS a raw Linux trap
reaches nothing that understands it, so the patch replaces the bodies of
`syscall0` to `syscall6` in `lib/std/os/linux/x86_64.zig` and
`lib/std/os/linux/aarch64.zig` with calls to
`__nonos_syscall`, the function the C library sends its own Linux-numbered
calls to (`userland/nonos_musl/overlay/src/nonos/sys.c`). That function
answers each call from NONOS calls and services or refuses it with a fixed
errno, so a Zig program and a C program get the same answers.

`nonos-zig` builds the program as an object for `x86_64-linux-musl` or
`aarch64-linux-musl` (`-fPIE`, Zig compiler-rt built in for stack probes
and the integer helpers), refuses an object that still holds a trap
(`syscall` on x86_64, `svc` on aarch64, read with `llvm-objdump`, since
binutils on an x86_64 machine does not read aarch64), and
hands it to `nonos-cc`, which links crt1, the C library and nothing else.

| Part | On NONOS |
|---|---|
| allocator (`init.gpa`, `std.heap.c_allocator`) | malloc in the C library, over MkMmap |
| files, directories (`std.Io.Dir`) | the C library: vfs_pool |
| `std.Thread` | pthreads over MkThreadSpawn |
| clocks (`std.Io.Clock`) | clock_gettime in the C library |
| the calls std makes itself | `__nonos_syscall`, through the patched `syscallN` |
| shared libraries | none: a static PIE, as for C |

`statx` is answered by the C library
(`userland/nonos_musl/overlay/src/nonos/statx.c`). Zig std asks it with no
fallback for a file length (`fileLength`), a path kind and a stat, and
refuses a stat whose mask lacks the type, mode, modification or change
time, inode, size or link count (`statFromLinux` in `lib/std/Io/Threaded.zig`).
The C library names all of them for a regular file, the change time being
the modification, as fstat gives it.

## Tests

`test/run.sh [out [arch]]` checks, on the build machine (the first two
only for x86_64, since nothing here runs an aarch64 program):
- `test/std_libc.zig` (the allocator, a file under /tmp written, read back
  and removed, a thread joined, two clock readings) built for the host
  prints `test/std_libc.expected`;
- the same file built with the patched library and linked with a
  `__nonos_syscall` that forwards only the calls the C library has a case
  for (`test/probe.sh`) prints the same and leaves no call unanswered;
- `nonos-zig` makes a static PIE of it with only relative relocations, and
  every function in it that traps is from the C library or its start files;
- `test/trap.zig`, which traps by itself, is refused and nothing is linked.

`tools/nonos_zig/test_zig.py` checks the pin and the unpack, and
`tools/nonos_zig/test_source.py` the pin and unpack of the source release.

## The std suite

`std/` builds the Zig std test suite of the pinned source release (which,
unlike the binary release, carries the tests and their data) as one
program, run by `std/runner.zig` in resumable batches with records in the
shape of the libc-test runner. `std/build.sh OUT nonos` patches the library
as `build.sh` does and links the NONOS C library and its start files;
`std/check-built.sh` keeps the program only as a static PIE with relative
relocations alone and every trap inside the C library. `std/build.sh OUT
linux` is the same suite on Linux, the reference. `std/check.sh` checks the
runner on this host. `userland/capsule_zig_std` carries the NONOS program
as a development tool, and `std/zig-std.steps` drives it on a booted image.
