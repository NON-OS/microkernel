# C and C++

This page is for a developer who writes a C or C++ program for NONOS. Both build on the NONOS C library, musl 1.2.6 with a native system-call layer (`userland/nonos_musl`), and C++ adds the LLVM 21.1.8 runtimes, libc++, libc++abi and libunwind (`userland/nonos_libcxx`). Status: built. The C library has a booted libc-test run with failures in [row O-R2](../../release/0.9.4/os-apps.md#runtimes-and-compilers); the C++ runtime has none (O-R3).

## Build the toolchain

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
```

The first builds `libc.a`, the start files, the headers and `nonos-cc` ([`userland/nonos_musl/build.sh:6`](../../../userland/nonos_musl/build.sh#L6 "out-dir")); the second installs the C++ runtimes into a copy of that sysroot and writes `nonos-c++` ([`userland/nonos_libcxx/build.sh:6`](../../../userland/nonos_libcxx/build.sh#L6 "out-dir")). For aarch64 each takes the machine and a directory of its own: `target/nonos_musl-aarch64 aarch64`, `target/nonos_libcxx-aarch64 aarch64`.

## Hello world

```c
#include <stdio.h>

int main(void)
{
	printf("hello from NONOS\n");
	return 0;
}
```

```
target/nonos_musl/nonos-cc -O2 -o hello hello.c
```

`nonos-cc` passes its arguments to clang for the NONOS triple and links them between the start files and `libc.a`, as a static PIE with no dynamic linker named ([`userland/nonos_musl/nonos-cc.in:33-36`](../../../userland/nonos_musl/nonos-cc.in#L33-L36 "-static-pie")). The loader of the kernel applies relative relocations alone, and that is all such a program holds.

```cpp
#include <iostream>

int main()
{
	std::cout << "hello from NONOS\n";
}
```

```
target/nonos_libcxx/nonos-c++ -std=c++23 -O2 -o hello hello.cc
```

`nonos-c++` compiles and links C++ as `nonos-cc` does C, with libc++, libc++abi and libunwind linked in and the unwind tables indexed, so exceptions unwind ([`userland/nonos_libcxx/nonos-c++.in:2-6`](../../../userland/nonos_libcxx/nonos-c++.in#L2-L6 "eh-frame-hdr")).

## How a call reaches NONOS

Every call of the C library goes through `__nonos_syscall`, and only the C library traps into the kernel; [the system call layer](system-calls.md) shows the path and the refusals. In C++, `std::thread`, `std::mutex` and `std::condition_variable` are pthreads over MkThreadSpawn and the kernel futex, and `std::atomic::wait` is `syscall(SYS_futex)`, which the C library serves ([`userland/nonos_musl/overlay/src/nonos/sys.c:678`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L678 "SYS_futex")).

## Not served

| What | Why | Code |
|---|---|---|
| `-shared`, `dlopen` | NONOS has no dynamic loader; both drivers refuse a shared object | [`userland/nonos_musl/nonos-cc.in:11-13`](../../../userland/nonos_musl/nonos-cc.in#L11-L13 "-shared"), [`userland/nonos_libcxx/nonos-c++.in:15-17`](../../../userland/nonos_libcxx/nonos-c++.in#L15-L17 "-shared") |
| `fork`, `vfork`, `exec` in place | a process starts from signed files; `posix_spawn` with ProcessSpawn starts one | [`userland/nonos_musl/overlay/src/nonos/sys.c:727-732`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L727-L732 "SYS_execve") |
| `popen`, `system` | they start `/bin/sh`, which only a development image carries, and need ProcessSpawn | [`userland/nonos_musl/overlay/src/nonos/spawn.c:296`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L296 "CAP_PROCESS_SPAWN") |
| IPv6, raw and Unix-domain named sockets | IPv4 TCP and UDP, and `socketpair`, only | [`userland/nonos_musl/overlay/src/nonos/sock.c:334-335`](../../../userland/nonos_musl/overlay/src/nonos/sock.c#L334-L335 "EAFNOSUPPORT") |
| memory both writable and executable | the kernel refuses it, so no JIT | [`userland/nonos_musl/overlay/src/nonos/map.c:35`](../../../userland/nonos_musl/overlay/src/nonos/map.c#L35 "WX(prot)") |

[`userland/nonos_musl/README.md`](../../../userland/nonos_musl/README.md) has every call, what it maps onto, and the limits that belong to services.

## Into an image

A C program becomes a capsule as in [Putting a program into an image](capsules.md), with the built program as `CAPSULE_PREBUILT_BIN`. The capsules built on this toolchain today are `libc-test`, the libc-test suite as one program ([`userland/capsule_libc_test/Capsule.mk:13`](../../../userland/capsule_libc_test/Capsule.mk#L13 "libc-test")), and the development tool `libcxx-test`, the libc++ container tests ([`userland/capsule_libcxx_test/Capsule.mk:14-15`](../../../userland/capsule_libcxx_test/Capsule.mk#L14-L15 "CAPSULE_DEV_ONLY")). Each Capsule.mk builds the C library through its one rule in [`mk/24-nonos-musl.mk:9`](../../../mk/24-nonos-musl.mk#L9 "NONOS_MUSL_CC"), so two capsules never build it twice.

The development tool `r-test` is R 4.6.2, C and Fortran on this C library and flang-rt, linked whole with its runner ([`userland/capsule_r_test/Capsule.mk`](../../../userland/capsule_r_test/Capsule.mk "CAPSULE_DEV_ONLY"), [`userland/nonos_r/build.sh`](../../../userland/nonos_r/build.sh)). R starts every program with `posix_spawn`, never `fork`, through its port file [`userland/nonos_r/proc.c:64`](../../../userland/nonos_r/proc.c#L64 "posix_spawn"); a refused start reads as status 127, as [`userland/nonos_r/calls.md`](../../../userland/nonos_r/calls.md) shows.

## Checks

- `userland/nonos_musl/test/fake/run.sh` runs the file, socket, poll, epoll and memory layers on the host against fake services, under AddressSanitizer, UndefinedBehaviorSanitizer and ThreadSanitizer, and takes each fix back out to show its test fails without it.
- `userland/nonos_libcxx/test/check-native.sh` holds the C++ runtime to the native check: no object traps by itself.
- `userland/nonos_musl/test/libc-test.steps` and `userland/nonos_libcxx/test/libcxx-test.steps` drive the two capsules on a development image with `tools/nonos-drive`.
- `userland/nonos_r/test/run.sh` builds the Linux reference of `r-test` and shows on the host that R loads `utils` with every start refused; `userland/nonos_r/test/r-test.steps` drives the capsule on a development image.
