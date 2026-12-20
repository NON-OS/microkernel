# nonos_node: tests and missing C library calls

The tests of the libuv port, and the C library calls node still lacks.

## Tests

`python3 -m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'`
checks the pins and the unpacker, and the node checks listed under "Checking node" (18 tests).

`test/run.sh [out [arch]]` first runs [`test/self.sh`](../test/self.sh), which holds the checks
to what they must refuse: an object and a program that trap by themselves
([`test/trap.c`](../test/trap.c)), the case reader on a sample switch, and a program on the
probe C library whose every answer is written down ([`test/probe_check.c`](../test/probe_check.c)).
It then builds the upstream test runner (`run-tests`) for NONOS and checks
the program ([`test/check-elf.sh`](../test/check-elf.sh)): a static PIE with only relative
relocations whose every trap is in a function of the C library. For x86_64
it then predicts how the tests go, on the build machine:

- [`test/probe-libc.sh`](../test/probe-libc.sh) builds the **probe C library**: the pinned musl with
  the NONOS call seam, so every call the library makes goes to
  `__nonos_syscall`, over [`test/probe_sys.c`](../test/probe_sys.c). That function answers each
  number the way the NONOS C library does ([`test/probe-cases.awk`](../test/probe-cases.awk) reads the
  switch cases of its sources): a call it does work for goes to the Linux
  host, a fixed refusal or fixed answer is given as written, and a call with
  no case is ENOSYS. [`test/probe_rules.h`](../test/probe_rules.h) also refuses the forms of
  forwarded calls the NONOS library refuses: a shared or executable file mapping, memory both
  writable and executable, a socket family other than IPv4 and AF_UNIX, a
  protocol other than TCP and UDP, a name for an AF_UNIX socket. Its
  `mprotect` rule is not the library: the probe keeps no list of PROT_NONE
  ranges, so a request without PROT_EXEC goes to the host for any range and
  one with PROT_EXEC is refused for any.
- [`test/run-probe.sh`](../test/run-probe.sh) runs each test as the upstream runner does, one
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
[`test/probe-cases.awk`](../test/probe-cases.awk) reads the present sources as it read those, but for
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
| `link` and `symlink` are EPERM, as `chown` and `fchown` were when this was run | 7: `fs_link`, `fs_symlink`, `fs_lutime`, `fs_chown`, `fs_copyfile`, `fs_file_loop`, `fs_fstat_st_dev` | the store has no links and no owners |
| the poll build serves no file times, process title or multicast, and tells no file from a socket | 8: `fs_futime`, `fs_utime`, `fs_utime_round`, `platform_output`, `process_title`, `udp_multicast_join`, `poll_bad_fdtype`, `poll_multiple_handles` | the Linux build |
| no case: `setpriority`, `sched_getparam`; `prctl` is EINVAL; AF_NETLINK is refused | 5: `process_priority`, `thread_priority`, `thread_name`, `thread_name_threadpool`, `ip6_addr_link_local` | listed below |
| the host, not NONOS: no route gives ECONNREFUSED here; one test dies with no message | 3: `tcp_close_while_connecting`, `tcp_connect_timeout`, `loop_init_oom` | a booted run |

`embed` times out: it waits in `poll` on the descriptor of the loop
(`uv_backend_fd`), which the poll build does not have.
`process_title_threadsafe` passes only when its reader thread starts after
its writers end, as the poll build keeps no title: of the eight runs whose
result was kept, on a host under load, it passed in four and failed in
four. It is the one name in
[`test/uv-probe-poll.varies`](../test/uv-probe-poll.varies), so no run is judged by it. `pwritev2` is listed
as unanswered and costs nothing: musl asks it first and falls back to
`pwritev`, which is answered.

The Linux build passes 366 of 507, and its 115 failures are:

| Cause | Tests |
|---|---|
| `fork` is ENOSYS | 47, the same as above |
| a name for an AF_UNIX socket is EOPNOTSUPP | 24: the 22 above, `pipe_getsockname_abstract`, `pipe_getsockname_autobind` |
| `inotify_init1` has no case | 19: `fs_event_*`, `fork_fs_events_*`, `queue_foreach_delete` |
| `link` and `symlink` are EPERM, as `chown` and `fchown` were when this was run | 14: the 7 above, each also in its `_iouring` form |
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
| `prctl(PR_SET_NAME)`, `prctl(PR_GET_NAME)` | `uv_thread_setname`, `uv_thread_getname` | served for the calling thread ([`thread_name.c:44`](../../nonos_musl/overlay/src/nonos/thread_name.c#L44 "PR_SET_NAME")); another thread is named through `/proc/self/task`, which is refused |
| `fork` | `uv_spawn`, behind `child_process` | ENOSYS; needs a `posix_spawn` path in libuv, and reaches signed capsules only |
| a socket of AF_NETLINK | `getifaddrs`, behind `os.networkInterfaces` | EAFNOSUPPORT |
