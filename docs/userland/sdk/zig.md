# Zig

This page is for a developer who writes a Zig program for NONOS. `nonos-zig` (`userland/nonos_zig`) compiles a Zig program with the pinned Zig 0.17.1 against the NONOS C library and links it with `nonos-cc` into the same static PIE a C program is. Status: built. Row [O-R8](../../release/0.9.4/os-apps.md#runtimes-and-compilers) is open; `zig-std` booted on 2026-12-15: cases 0 to 314 all pass but 2 that hung, and the run from case 315 is not finished; Linux gives total 3406, pass 3374, skip 32 ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Build the toolchain

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_zig/build.sh target/nonos_zig
```

`build.sh` fetches the pinned compiler, refuses it unless its sha256 is the one `tools/nonos_zig/pins.py` holds, copies its library and applies the system-call patch to it, and writes `nonos-zig` ([`userland/nonos_zig/build.sh:7`](../../../userland/nonos_zig/build.sh#L7 "out-dir")). For aarch64: `NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_zig/build.sh target/nonos_zig-aarch64 aarch64`. The compiler is the one `pins.py` pins for the build machine, x86_64 Linux or an arm64 Mac; any other build machine is refused by name.

## Hello world

```zig
const std = @import("std");

pub fn main(init: std.process.Init) u8 {
    var buf: [64]u8 = undefined;
    var w = std.Io.File.stdout().writerStreaming(init.io, &buf);
    w.interface.print("hello from NONOS\n", .{}) catch return 1;
    w.interface.flush() catch return 1;
    return 0;
}
```

```
target/nonos_zig/nonos-zig hello.zig -o hello
```

The form of the command is that of [`userland/nonos_zig/nonos-zig.in:2`](../../../userland/nonos_zig/nonos-zig.in#L2 "nonos-zig FILE.zig -o OUT"); the writer is the one `test/std_libc.zig` prints its results with ([`userland/nonos_zig/test/std_libc.zig:66-82`](../../../userland/nonos_zig/test/std_libc.zig#L66-L82 "writerStreaming")), and that file is the fuller example: the allocator, a file under `/tmp`, a thread and the clocks.

## How a call reaches NONOS

With `-lc`, Zig std sends most of its work to the C library. The calls it still makes as raw Linux system calls, futex waits, `getdents64`, `mprotect` and others, would reach nothing on NONOS, so `std-syscall.patch` (and `std-syscall-aarch64.patch`) replaces the bodies of `syscall0` to `syscall6` with calls of `__nonos_syscall`, the function the C library answers its own calls with. A Zig program and a C program get the same answers: [the system call layer](system-calls.md) lists them.

`nonos-zig` builds the program as an object, disassembles it, and refuses one that still holds a `syscall` or `svc` before anything is linked ([`userland/nonos_zig/nonos-zig.in:18-24`](../../../userland/nonos_zig/nonos-zig.in#L18-L24 "traps into the kernel itself")).

## Not served

Zig std on NONOS has what the C library has and refuses what it refuses: no shared library (the program is one static PIE), no `fork` or `execve`, IPv4 sockets alone, and no memory both writable and executable.

## Into an image

Two development tool capsules carry Zig programs. `zig-test` runs seven checks of std, and its `Capsule.mk` builds the toolchain and the program by the same command ([`userland/capsule_zig_test/Capsule.mk:50-52`](../../../userland/capsule_zig_test/Capsule.mk#L50-L52 "nonos-zig")). `zig-std` runs the Zig std test suite of the pinned source release in batches ([`userland/capsule_zig_std/Capsule.mk:13-14`](../../../userland/capsule_zig_std/Capsule.mk#L13-L14 "zig-std")). [Putting a program into an image](capsules.md) follows `zig-test` through every step.

## Checks

`userland/nonos_zig/test/run.sh` builds `test/std_libc.zig` for the host and against the patched library with a `__nonos_syscall` that forwards only the calls the C library has a case for, holds both to `test/std_libc.expected`, and shows that `test/trap.zig`, which traps by itself, is refused.
