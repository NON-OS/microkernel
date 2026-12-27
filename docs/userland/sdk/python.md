# Python

This page is for a developer who writes Python for NONOS. The interpreter is CPython 3.14 built against the NONOS C library as one static program, `cpython`, with every extension module linked in (`userland/nonos_cpython`). Status: built. No booted run of the test suite is recorded ([row O-R5](../../release/0.9.4/os-apps.md#runtimes-and-compilers)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_cpython/build.sh target/nonos_cpython
```

`build.sh` builds a CPython of the same version for the build machine, then zlib, OpenSSL, sqlite, libffi, xz, bzip2 and zstd for NONOS, then CPython itself ([`userland/nonos_cpython/build.sh:1-9`](../../../userland/nonos_cpython/build.sh#L1-L9 "out-dir")). It writes `bin/cpython`, the standard library as `lib/python314.zip`, and the pip wheel with the configuration that keeps pip offline. CPython is configured with `--disable-shared` ([`userland/nonos_cpython/build.sh:237`](../../../userland/nonos_cpython/build.sh#L237 "--disable-shared")). For aarch64 the second argument is the machine, after the C library is built for it.

## Hello world

A Python program needs no build step: the interpreter in the image runs it. The development image steps file starts it on one-liners from the Terminal, the first of them:

```
cpython -c "import sys; print(sys.version)"
```

([`userland/nonos_cpython/test/cpython-smoke.steps:62`](../../../userland/nonos_cpython/test/cpython-smoke.steps#L62 "cpython -c")). The same file runs `json`, `zlib`, `hashlib`, a thread, a name lookup and `pip --version` the same way. The standard library comes from `/usr/lib/python314.zip` in the store of the image ([`mk/40-boot-disk.mk:133`](../../../mk/40-boot-disk.mk#L133 "python314.zip")).

## How a call reaches NONOS

CPython is a C program: every call goes through the C library and `__nonos_syscall` ([the system call layer](system-calls.md)). Three patches change CPython for NONOS:

- `patches/posixsubprocess-spawn.patch`: `subprocess` starts a child with `posix_spawn` instead of a fork, and refuses `preexec_fn`, a session, a process group, a user to become and descriptors to pass. Only a development image grants cpython ProcessSpawn; on a release image the spawn fails with EPERM ([capsule_cpython](../../../userland/capsule_cpython/README.md)).
- `patches/ctypes-no-exec-memory.patch`: `import ctypes` works without executable memory; a C callback made from a Python function fails with `OSError(ENOTSUP)`.
- `patches/sysconfig-platform.patch`: the platform name `sysconfig` reports.

## Not served

| What | Why | Code |
|---|---|---|
| `os.fork`, `os.forkpty`, `pty.openpty` | absent: CPython is configured without them, as on WASI, so code that checks `hasattr(os, "fork")` takes its no-fork path | [`userland/nonos_cpython/config.site:21-25`](../../../userland/nonos_cpython/config.site#L21-L25 "ac_cv_func_fork") |
| `select.epoll` | not built; `selectors` uses `poll` | [`userland/nonos_cpython/config.site:8-9`](../../../userland/nonos_cpython/config.site#L8-L9 "ac_cv_func_epoll_create") |
| `multiprocessing` locks (`SemLock`) | named semaphores need a file shared between processes | [`userland/nonos_cpython/config.site:15`](../../../userland/nonos_cpython/config.site#L15 "ac_cv_posix_semaphores_enabled") |
| loading an extension module from a file | no dynamic loader; every module is in the program | [`userland/nonos_cpython/lib-dynload.txt:1-2`](../../../userland/nonos_cpython/lib-dynload.txt#L1-L2 "no dynamic") |
| IPv6 sockets | the socket layer is IPv4 | [`userland/nonos_musl/overlay/src/nonos/sock.c:334`](../../../userland/nonos_musl/overlay/src/nonos/sock.c#L334 "AF_INET") |

`pip` installs offline only, from the wheelhouse of the packages drive at `/pkg`; with no drive mounted it says so.

## Into an image

`cpython` is a tool app, not a development tool: `userland/apps.list` names it ([`userland/apps.list:12`](../../../userland/apps.list#L12 "cpython")), and the kernel embeds it when its own feature, `nonos-capsule-cpython`, is on, which `nonos-tool-capsules` turns on with every other tool app ([`src/userspace/tool_capsules/apps.rs:97-123`](../../../src/userspace/tool_capsules/apps.rs#L97-L123 "tool.cpython")), as every profile in `tools/nix/profiles.json` but `core` has it. It asks for CoreExec, Network, IPC, Memory and FileSystem, with Debug optional ([`userland/capsule_cpython/Capsule.mk:18-20`](../../../userland/capsule_cpython/Capsule.mk#L18-L20 "CAPSULE_REQUIRED_CAPS")), and may send to `net.dns`, `net.sockets` and `vfs_pool` ([`userland/capsule_cpython/Capsule.mk:39`](../../../userland/capsule_cpython/Capsule.mk#L39 "CAPSULE_IPC_PEERS")). A Python program runs under that capsule and its grant; a program that needs another grant needs a capsule of its own, made as in [Putting a program into an image](capsules.md).

## Checks

`userland/nonos_cpython/test/check-native.sh` holds the program to the native check. `userland/nonos_cpython/test/regrtest.steps` runs the test suite a module at a time on a development image that carries it, and `tools/nonos_libc_compare --suite regrtest` compares the result with the same run on Linux.
