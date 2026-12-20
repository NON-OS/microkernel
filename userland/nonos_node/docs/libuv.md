# nonos_node: libuv

How libuv is built for NONOS, how it reaches the system, and how its event
loop runs.

## Building libuv

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_node/build-libuv.sh target/nonos_node
userland/nonos_node/test/run.sh target/nonos_node
```

For aarch64 each step takes the machine and a directory of its own
(`target/nonos_musl-aarch64 aarch64`, `NONOS_MUSL=target/nonos_musl-aarch64`,
`target/nonos_node-aarch64 aarch64`). `build-libuv.sh` compiles every source
with `nonos-cc` and writes `libuv.a`, a copy of the headers, and `cflags`,
the flags a program that includes `uv.h` is compiled with. libuv is C: no
C++ runtime is linked.

## How libuv reaches NONOS

libuv traps into the kernel nowhere by itself. `check-traps.sh` disassembles
every object and stops the build on a `syscall` (x86_64) or `svc` (aarch64)
instruction; 39 objects (35 in the Linux build) hold none. Where libuv makes
a numbered call, it calls `syscall(2)` of the C library, which sends it to
`__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:731`](../../nonos_musl/overlay/src/nonos/sys.c#L731 "__nonos_syscall")),
so no source of libuv is patched:

| libuv source | Call | The NONOS C library answers |
|---|---|---|
| `unix/core.c` | `SYS_close`, `SYS_gettid` | `fd.c`, `sys.c` |
| `unix/linux.c` | `statx`, `copy_file_range`, `getrandom` | `statx.c`, `fd.c`, `sys.c` |
| `unix/linux.c` | `io_uring_setup` | ENOSYS, as a kernel built without io_uring ([`sys.c:675`](../../nonos_musl/overlay/src/nonos/sys.c#L675 "SYS_io_uring_setup")); libuv then uses epoll and its thread pool |
| `unix/linux.c` | `io_uring_enter`, `io_uring_register` | never made without a ring; no case, so ENOSYS |
| `unix/random-sysctl-linux.c` | `_sysctl` | no case, so ENOSYS, as Linux since 5.5; reached only if `getrandom` fails |

Under Linux conditionals libuv includes one header of the Linux kernel,
`<linux/errqueue.h>`. The NONOS sysroot carries none but the futex
operations, so [`include/linux/errqueue.h`](../include/linux/errqueue.h) here gives the one record
`unix/udp.c` reads. net.sockets keeps no error queue, so no message on NONOS
carries it.

## The event loop

libuv has two builds that fit NONOS, and `build-libuv.sh` chooses by reading
the sources of the C library it builds against:

- **epoll**: libuv as built for Linux (`unix/linux.c`). The loop waits in
  epoll, which the C library serves from its own poll
  ([`userland/nonos_musl/overlay/src/nonos/epoll_calls.c:32`](../../nonos_musl/overlay/src/nonos/epoll_calls.c#L32 "SYS_epoll_create1")),
  and is woken through an eventfd, a counter the C library keeps in the
  process
  ([`userland/nonos_musl/overlay/src/nonos/eventfd.c:115`](../../nonos_musl/overlay/src/nonos/eventfd.c#L115 "SYS_eventfd2")).
  Chosen when the C library has cases for both `epoll_create1` and
  `eventfd2`.
- **poll**: libuv as built for a POSIX system with no event queue of its
  own (`unix/posix-poll.c`, with the platform files libuv builds for
  Cygwin). The loop waits in `poll(2)` and is woken through a pipe. Every
  source, and every program that includes `uv.h`, is compiled with
  `-U__linux__ -D__GNU__`, the conditionals libuv has for such a system.

The C library has both cases, so the Linux build is the one chosen. It is
the one node needs: V8 and node read `__linux__` themselves, and the layout
of `uv_loop_t` differs between the two. `UV_BACKEND=poll` forces the poll
build.
