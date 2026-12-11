# nonos_node: Node.js for NONOS

Node.js 26.15.0, the current LTS release, ported natively to NONOS: on the
NONOS C library (`userland/nonos_musl`) and C++ runtime
(`userland/nonos_libcxx`), never under the Linux personality. This page is
for someone building or changing the port. It states what is built, what
was measured on the build machine, and what each remaining part needs.

What is built: libuv, the event loop and system layer of Node.js, as a
static library for x86_64 and aarch64, and its upstream test runner as a
NONOS static PIE. V8 and node itself are not built by this directory; the
last section is the plan for them. No part of the port has run on a booted
NONOS.

## Sources

`tools/nonos_node/pins.py` pins two tarballs by sha256:

- `node-v26.15.0.tar.xz` from nodejs.org, with the sha256 that
  `nodejs.org/dist/v26.15.0/SHASUMS256.txt` gives. It carries `deps/uv`
  (libuv 1.52.1), `deps/v8` (V8 14.6, build 202, patch 34) and every other dependency.
- `libuv-v1.52.1.tar.gz` from dist.libuv.org, for the `test` directory,
  which the Node.js tarball leaves out. Its `include` directory is byte for
  byte the one in `deps/uv`; under `src`, Node.js carries changes to
  `unix/fs.c`, `uv-common.c` and two Windows files. The library is built
  from `deps/uv`, the copy node links.

`python3 -m nonos_node node|libuv [out] [--part DIR]` (run in `tools/`)
fetches a tarball into `target/src-cache`, refuses it unless its sha256 is
the pinned one, and unpacks all of it or only the parts named. A member that
is a link, or that leaves the tree, stops the unpack.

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
([`userland/nonos_musl/overlay/src/nonos/sys.c:840`](../nonos_musl/overlay/src/nonos/sys.c#L840 "__nonos_syscall")),
so no source of libuv is patched:

| libuv source | Call | The NONOS C library answers |
|---|---|---|
| `unix/core.c` | `SYS_close`, `SYS_gettid` | `fd.c`, `sys.c` |
| `unix/linux.c` | `statx`, `copy_file_range`, `getrandom` | `statx.c`, `fd.c`, `sys.c` |
| `unix/linux.c` | `io_uring_setup` | ENOSYS, as a kernel built without io_uring ([`sys.c:787`](../nonos_musl/overlay/src/nonos/sys.c#L787 "SYS_io_uring_setup")); libuv then uses epoll and its thread pool |
| `unix/linux.c` | `io_uring_enter`, `io_uring_register` | never made without a ring; no case, so ENOSYS |
| `unix/random-sysctl-linux.c` | `_sysctl` | no case, so ENOSYS, as Linux since 5.5; reached only if `getrandom` fails |

Under Linux conditionals libuv includes one header of the Linux kernel,
`<linux/errqueue.h>`. The NONOS sysroot carries none but the futex
operations, so `include/linux/errqueue.h` here gives the one record
`unix/udp.c` reads. net.sockets keeps no error queue, so no message on NONOS
carries it.

## The event loop

libuv has two builds that fit NONOS, and `build-libuv.sh` chooses by reading
the sources of the C library it builds against:

- **epoll**: libuv as built for Linux (`unix/linux.c`). The loop waits in
  epoll, which the C library serves from its own poll
  ([`userland/nonos_musl/overlay/src/nonos/epoll_calls.c:32`](../nonos_musl/overlay/src/nonos/epoll_calls.c#L32 "SYS_epoll_create1")),
  and is woken through an eventfd, a counter the C library keeps in the
  process
  ([`userland/nonos_musl/overlay/src/nonos/eventfd.c:115`](../nonos_musl/overlay/src/nonos/eventfd.c#L115 "SYS_eventfd2")).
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

## Tests

`python3 -m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'`
checks the pins and the unpacker (5 tests).

`test/run.sh [out [arch]]` first runs `test/self.sh`, which holds the checks
to what they must refuse: an object and a program that trap by themselves
(`test/trap.c`), the case reader on a sample switch, and a program on the
probe C library whose every answer is written down (`test/probe_check.c`).
It then builds the upstream test runner (`run-tests`) for NONOS and checks
the program (`test/check-elf.sh`): a static PIE with only relative
relocations whose every trap is in a function of the C library. For x86_64
it then predicts how the tests go, on the build machine:

- `test/probe-libc.sh` builds the **probe C library**: the pinned musl with
  the NONOS call seam, so every call the library makes goes to
  `__nonos_syscall`, over `test/probe_sys.c`. That function answers each
  number the way the NONOS C library does (`test/probe-cases.awk` reads the
  switch cases of its sources): a call it does work for goes to the Linux
  host, a fixed refusal or fixed answer is given as written, and a call with
  no case is ENOSYS. `test/probe_rules.h` also refuses the forms of
  forwarded calls the NONOS library refuses: a file mapping, memory both
  writable and executable, a socket family other than IPv4 and AF_UNIX, a
  protocol other than TCP and UDP, a name for an AF_UNIX socket. Its
  `mprotect` rule is not the library: the probe keeps no list of PROT_NONE
  ranges, so a request without PROT_EXEC goes to the host for any range and
  one with PROT_EXEC is refused for any.
- `test/run-probe.sh` runs each test as the upstream runner does, one
  process per test part, and writes the record: the tests that did not
  pass, and each call refused or left unanswered.

The record of each build is kept in `test/`, and `run.sh` fails when a run
differs from it. A test whose result goes by scheduling is named in
`test/uv-probe-BACKEND.varies`: it is run, listed as VARIES and not judged,
so it counts neither as a pass nor as a failure.

| Build | Record | Tests | Pass | Fail | Time out | Skip themselves | Not judged |
|---|---|---|---|---|---|---|---|
| epoll | `uv-probe-epoll.record` | 507 | 366 | 115 | 0 | 26 | 0 |
| poll (`UV_BACKEND=poll`) | `uv-probe-poll.record` | 450 | 308 | 111 | 1 | 29 | 1 |

Both records were measured on an x86_64 Linux 6.18 host against the C
library as it was before it answered `eventfd2`. For the epoll row the
probe was built with `PROBE_ASSUME=SYS_eventfd2`, which forwards a call the
library has no case for, as the probe now forwards it by itself:
`test/probe-cases.awk` reads the present sources as it read those, but for
`eventfd` and `eventfd2`, which it now lists as forwarded. Neither record
has been measured again since; `run.sh` on the build machine does that.
Each row is a prediction and not a NONOS result: the host answers every
forwarded call, the eventfd of the host among them, so vfs_pool,
net.sockets, the kernel and the counter of the C library are not in it.
For aarch64 the runner is built and checked (62 functions trap, all in the
C library; 65 on x86_64) and not run: nothing on the build machine runs an
aarch64 program.

What the 111 failures of the poll build come from:

| Cause | Tests | What it needs |
|---|---|---|
| `fork` is ENOSYS, and `uv_spawn` forks and execs | 47: `spawn_*`, `ipc_*`, `fork_*`, `stdio_over_pipes`, `kill`, `process_ref` and others | NONOS starts signed capsules only (MkProcSpawn behind `posix_spawn`); libuv has no `posix_spawn` path on Linux |
| a name for an AF_UNIX socket is EOPNOTSUPP | 22: `pipe_*`, `ipc_send_recv_*`, `shutdown_close_pipe`, `udp_send_unix`, `handle_fileno` | NONOS has no Unix-domain namespace between programs |
| no file watcher in the poll build | 19: `fs_event_*`, `fork_fs_events_*` | the Linux build asks inotify, which has no case |
| `link`, `symlink`, `chown` and `fchown` are EPERM | 7: `fs_link`, `fs_symlink`, `fs_lutime`, `fs_chown`, `fs_copyfile`, `fs_file_loop`, `fs_fstat_st_dev` | the store has no links and no owners |
| the poll build serves no file times, process title or multicast, and tells no file from a socket | 8: `fs_futime`, `fs_utime`, `fs_utime_round`, `platform_output`, `process_title`, `udp_multicast_join`, `poll_bad_fdtype`, `poll_multiple_handles` | the Linux build |
| no case: `setpriority`, `sched_getparam`; `prctl` is EINVAL; AF_NETLINK is refused | 5: `process_priority`, `thread_priority`, `thread_name`, `thread_name_threadpool`, `ip6_addr_link_local` | listed below |
| the host, not NONOS: no route gives ECONNREFUSED here; one test dies with no message | 3: `tcp_close_while_connecting`, `tcp_connect_timeout`, `loop_init_oom` | a booted run |

`embed` times out: it waits in `poll` on the descriptor of the loop
(`uv_backend_fd`), which the poll build does not have.
`process_title_threadsafe` passes only when its reader thread starts after
its writers end, as the poll build keeps no title: of the eight runs whose
result was kept, on a host under load, it passed in four and failed in
four. It is the one name in
`test/uv-probe-poll.varies`, so no run is judged by it. `pwritev2` is listed
as unanswered and costs nothing: musl asks it first and falls back to
`pwritev`, which is answered.

The Linux build passes 366 of 507, and its 115 failures are:

| Cause | Tests |
|---|---|
| `fork` is ENOSYS | 47, the same as above |
| a name for an AF_UNIX socket is EOPNOTSUPP | 24: the 22 above, `pipe_getsockname_abstract`, `pipe_getsockname_autobind` |
| `inotify_init1` has no case | 19: `fs_event_*`, `fork_fs_events_*`, `queue_foreach_delete` |
| `link`, `symlink`, `chown` and `fchown` are EPERM | 14: the 7 above, each also in its `_iouring` form |
| no case: `setpriority`, `sched_getparam`, `sched_setaffinity`, `recvmmsg`; `prctl` is EINVAL | 6: `process_priority`, `thread_priority`, `thread_affinity`, `udp_mmsg`, `thread_name`, `thread_name_threadpool` |
| a socket of AF_NETLINK or AF_INET6 is EAFNOSUPPORT | 3: `ip6_addr_link_local`, `platform_output`, `udp_recvmsg_unreachable_error6` |
| the host, not NONOS | 2: `tcp_close_while_connecting`, `tcp_connect_timeout` |

## C library calls still missing

Each was asked by a test run and has no case in `__nonos_syscall`, or is
refused where libuv needs an answer:

| Call | Asked by | Without it |
|---|---|---|
| `inotify_init1`, and with it `inotify_add_watch` and `inotify_rm_watch` | `uv_fs_event_start`, behind `fs.watch` | `fs.watch` fails with ENOSYS |
| `recvmmsg` | a UDP handle made with `UV_UDP_RECVMMSG` | each read fails with ENOSYS |
| `sched_getparam`, `setpriority` | `uv_thread_getpriority`, `uv_os_setpriority`, behind `os.setPriority` | ENOSYS to the caller |
| `sched_setaffinity` | `uv_thread_setaffinity` | ENOSYS to the caller |
| `prctl(PR_SET_NAME)`, `prctl(PR_GET_NAME)` | `uv_thread_setname`, `uv_thread_getname` | EINVAL; threads stay unnamed |
| `fork` | `uv_spawn`, behind `child_process` | ENOSYS; needs a `posix_spawn` path in libuv, and reaches signed capsules only |
| a socket of AF_NETLINK | `getifaddrs`, behind `os.networkInterfaces` | EAFNOSUPPORT |

## The plan for V8 and node

Nothing in this section is built by this directory. Each point is read from
the pinned sources and from NONOS as cited, in the order the work goes.

**1. Toolchain.** Node.js 26 needs clang 19.1 or later and C++20
(`BUILDING.md` of the release); libc++ 21 in `userland/nonos_libcxx` needs
clang 19 too. `CC` and `CXX` are `nonos-cc` and `nonos-c++`.

**2. Configure.** `python3 configure.py --dest-os=linux --dest-cpu=x64
--fully-static --without-intl --v8-lite-mode --v8-disable-temporal-support
--without-npm`. `--fully-static` links with `-static-pie`, the form NONOS
loads, and `test/check-elf.sh` checks the result. `--without-intl` leaves
ICU out. Temporal is Rust code (`deps/crates`) and has no NONOS C library
target.

**3. No JIT.** MkMmap refuses memory that is both writable and executable
([`src/syscall/microkernel/memory/consts.rs:44`](../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).
The C library passes the protection of an anonymous mapping to MkMmap as
asked, PROT_EXEC included, and maps no file
([`userland/nonos_musl/overlay/src/nonos/sys.c:109`](../nonos_musl/overlay/src/nonos/sys.c#L109 "do_mmap")).
NONOS has no call that changes the protection of a mapping: `mprotect` in
the C library only turns a range it mapped PROT_NONE into a fresh zeroed
mapping, and is ENOSYS for any other range
([`userland/nonos_musl/overlay/src/nonos/sys.c:134`](../nonos_musl/overlay/src/nonos/sys.c#L134 "do_mprotect")).
A program can therefore map memory it may run, and can never put code of
its own in it. V8 has to be built with `--v8-lite-mode`: the `jitless` flag
is on by default, the interpreter runs bytecode, the builtins are in the
program text, WebAssembly is off, and V8 reserves no code range
(`Isolate::RequiresCodeRange`).

**4. Memory.** V8 reserves address space with a PROT_NONE mapping and
commits parts of it with `mprotect`, which the C library serves once per
range. It also gives memory back with a fixed PROT_NONE mapping over a live
range (`OS::DecommitPages` in `deps/v8/src/base/platform/platform-posix.cc`),
which MkMmap refuses, and protects a live range back to PROT_NONE, which is
ENOSYS. A PROT_NONE mapping on NONOS is backed by frames, so a reservation
costs its size. V8 needs either a platform layer that treats decommit as
zeroing, or a kernel call that changes a mapping, which is a design of its
own.

**5. Programs the build runs.** The build runs `mksnapshot` (V8) and
`node_mksnapshot` as it goes, and nothing on the build machine runs a NONOS
program. Linked with the probe C library the same objects run on the build
machine and name every call NONOS would not answer; node is then linked
again for NONOS. The probe forwards `mprotect` to the host, so it does not
show the refusals of point 4.

**6. Child processes.** `child_process` goes through `uv_spawn`, which
forks. On NONOS it needs a `posix_spawn` path in libuv, and reaches signed
capsules only.

**Guest job.** The first booted run is `run-tests` of the Linux build in a
dev-only capsule, compared test by test with the record here.
