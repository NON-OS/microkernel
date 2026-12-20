# nonos_node: Node.js for NONOS

Node.js 26.15.0, the current LTS release, ported natively to NONOS: on the
NONOS C library (`userland/nonos_musl`) and C++ runtime
(`userland/nonos_libcxx`), never under the Linux personality. This page is
for someone building or changing the port. It states what is built, what
was measured on the build machine, and what each remaining part needs.

What is built: libuv, the event loop and system layer of Node.js, as a
static library for x86_64 and aarch64, and its upstream test runner as a
NONOS static PIE. For node itself this directory holds the build
(`build-node.sh`: V8 jitless, one static PIE on the NONOS C library and
that libuv), its checks and a test subset; no node has been built from it
yet. No part of the port has run on a booted NONOS.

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
([`userland/nonos_musl/overlay/src/nonos/sys.c:731`](../nonos_musl/overlay/src/nonos/sys.c#L731 "__nonos_syscall")),
so no source of libuv is patched:

| libuv source | Call | The NONOS C library answers |
|---|---|---|
| `unix/core.c` | `SYS_close`, `SYS_gettid` | `fd.c`, `sys.c` |
| `unix/linux.c` | `statx`, `copy_file_range`, `getrandom` | `statx.c`, `fd.c`, `sys.c` |
| `unix/linux.c` | `io_uring_setup` | ENOSYS, as a kernel built without io_uring ([`sys.c:675`](../nonos_musl/overlay/src/nonos/sys.c#L675 "SYS_io_uring_setup")); libuv then uses epoll and its thread pool |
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
checks the pins and the unpacker, and the node checks listed under "Checking node" (18 tests).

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
  forwarded calls the NONOS library refuses: a shared or executable file mapping, memory both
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
`test/uv-probe-poll.varies`, so no run is judged by it. `pwritev2` is listed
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
| `prctl(PR_SET_NAME)`, `prctl(PR_GET_NAME)` | `uv_thread_setname`, `uv_thread_getname` | served for the calling thread ([`thread_name.c:30`](../nonos_musl/overlay/src/nonos/thread_name.c#L30 "PR_SET_NAME")); another thread is named through `/proc/self/task`, which is refused |
| `fork` | `uv_spawn`, behind `child_process` | ENOSYS; needs a `posix_spawn` path in libuv, and reaches signed capsules only |
| a socket of AF_NETLINK | `getifaddrs`, behind `os.networkInterfaces` | EAFNOSUPPORT |

## Building node

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
userland/nonos_node/build-libuv.sh target/nonos_node
userland/nonos_node/build-node.sh target/nonos_node-build
```

For aarch64 each step takes the `-aarch64` directory and the machine, as
for libuv (`build-node.sh target/nonos_node-build-aarch64 aarch64`). The
build needs clang 19.1 or later on PATH (`BUILDING.md` of the release);
`build-node.sh` refuses an older one. It runs two jobs, niced, and stops
before a stage that would start under 12 GB free.

`build-node.sh` unpacks the pinned tree, applies `patches/` with no fuzz,
writes the compiler drivers of the target (`nonos-cc` and `nonos-c++` with
`include/linux`), runs `configure.py` with `configure.args`, runs
`make node`, and refuses the result unless `check-native.sh` holds. The
gyp files link `-ldl`, `-lm`, `-lrt`, `-lpthread` and `-latomic`; the NONOS
C library holds those functions in `libc.a` and compiler-rt in the
builtins the drivers link, so each of the five is an empty archive.

**A cross build.** `--cross-compiling` builds the programs the build runs
(torque, mksnapshot, node_js2c) for the build machine with its clang, and
everything else for NONOS. Patch 0003 keeps the libraries configure names
for the target (`-static-pie`, `-L`, `-luv`) off those programs and gives
node_js2c the bundled libuv built for the build machine. A cross build has
no start-up snapshot of node (`--without-node-snapshot`): node_mksnapshot
would have to run on NONOS. node then builds its start-up state from its
JavaScript at every start; the snapshot of V8 itself is made by mksnapshot.

**What configure.args leaves out, and why.**

| Argument | Why |
|---|---|
| `--without-intl` | No ICU. small-icu would build ICU and its data with this build and run its data tools on the build machine, for `Intl`, which no part of node needs to start or to serve files and sockets; Temporal needs ICU and Rust (`--v8-disable-temporal-support`). `Intl` is undefined, and tests that need it are out of the subset. |
| `--without-inspector` | No debugger protocol, and no port it listens on. |
| `--without-npm` | npm is not node, and the subset spawns no npm. |
| `--without-lief` | LIEF writes single executable applications into a program; not used. |
| `--without-ffi` | A closure of libffi is memory both written and executed, which MkMmap refuses. |

**The libuv.** `--shared-libuv` names the directory of `build-libuv.sh`:
its headers, and `-luv`, which `-static-pie` resolves to `libuv.a`. node
therefore links the libuv built and tested above, not a second build of
`deps/uv` with other flags. `build-node.sh` refuses the poll build: node, V8
and the layout of `uv_loop_t` read `__linux__`.

## No JIT and no fault handler

MkMmap refuses memory that is both writable and executable
([`src/syscall/microkernel/memory/consts.rs:44`](../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).
The C library passes the protection of an anonymous mapping to MkMmap as
asked and maps a file only private and not executable
([`userland/nonos_musl/overlay/src/nonos/map.c:73`](../nonos_musl/overlay/src/nonos/map.c#L73 "__nonos_mmap")),
and its `mprotect` goes to MkMprotect, which refuses execute gained by a
page that is not executable and write on one that is
([`userland/nonos_musl/overlay/src/nonos/protect.c:33`](../nonos_musl/overlay/src/nonos/protect.c#L33 "__nonos_mprotect")).
No fault reaches a handler. node is therefore built so that V8 generates
no code at run time and nothing waits for a SIGSEGV:

| Setting | Where | Effect |
|---|---|---|
| `--v8-lite-mode` | configure | `V8_LITE_MODE`; lite mode implies jitless (`flag-definitions.h`) |
| `--v8-jitless`, `v8_jitless=1` | patch 0001 | `V8_JITLESS`: the `jitless` flag is read-only and on, and `--no-jitless` is ignored (`flags.cc`, readonly flags never change) |
| `v8_enable_sparkplug=0`, `v8_enable_maglev=0` | patch 0001 | no baseline or mid-tier compiler is built |
| `v8_enable_turbofan=0` | patch 0001 | the compiler set of the target, the one node links, holds `turbofan-disabled.cc` alone; Turbofan is built into the mksnapshot of the build machine alone, which generates the builtins |
| `v8_enable_webassembly=0` | patch 0001 | no WebAssembly, and no trap handler of V8 (`src/trap-handler` is built with WebAssembly only) or guard regions of WebAssembly memory |
| `NODE_USE_V8_WASM_TRAP_HANDLER=0` | patch 0002 | node installs no SIGSEGV handler at start (`TrapWebAssemblyOrContinue`); its `--disable-wasm-trap-handler` has nothing left to turn off |
| `v8_enable_sandbox=0`, `v8_enable_pointer_compression=0` | configure defaults | no pointer cage and no guard regions around one |
| `--no-freeze-flags-after-init` | set by node at start | V8 never makes its flags read-only with `mprotect`; MkMprotect would serve that change, read-write to read-only ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")), and the flag stays as it was set |

`jitless` also makes V8 interpret every regular expression
(`regexp_interpret_all`) and reserve no code range
(`Isolate::RequiresCodeRange`), so the embedded builtins are never copied
into executable memory. `check-native.sh` reads `config.gypi` of the tree
for the five V8 settings and refuses a node whose symbols name the Turbofan
pipeline (`PipelineImpl`), `BaselineCompiler`, `MaglevCompiler`,
`trap_handler` or `TrapWebAssemblyOrContinue`.

## Checking node

Right after configure, before any compiling, `build-node.sh` runs
`python3 -m nonos_node.linked` over the makefiles configure wrote
(`tools/nonos_node/linked.py`): it reads every object of
`node.target.mk` and of each static library of the target it links, and
refuses the tree when node would link `compiler/pipeline.o`,
`compiler/turbofan-enabled.o`, the baseline compiler, an object of
`maglev`, `wasm` or `trap-handler`, or lacks `compiler/turbofan-disabled.o`.

`check-native.sh [build-out [arch]]`, which `build-node.sh` runs last,
holds three things with `tools/nonos-native-check`: no member of any static
library of the target, nor `libuv.a`, traps by itself; `node` is a static
PIE with relative relocations only, whose every trap is the function of
that name in the NONOS C library; and the jitless settings above.

Checked without building node:

- `python3 -m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'`:
  the pins, the unpack, the patch series and `configure.args`, the check
  of the makefiles (`linked.py`, over made makefiles) and the rule of the
  test subset.
- `cd tools && python3 -m nonos_node.apply`: the series applies with no
  fuzz to the files it changes in the pinned tarball.
- `test/check-native-test.sh NONOS_MUSL WORK`: a made tree passes
  `check-native.sh`; a trapping member, a node linked for the build
  machine, Turbofan configured and the fault handler of node are each
  refused.
- `test/run-parallel-test.sh`: the runner of the subset gives each made
  test its verdict, with the node of the build machine.

## The test subset

`test/node-parallel.txt` lists the tests of `test/parallel` in the pinned
release that one node can run with no child process, no network beyond
loopback IPv4, no inspector, no compiler, no `Intl`, and only flags a
Worker takes: 3278 of the 5157 files there. The rule is in
`tools/nonos_node/parallel.py`, and `python3 -m nonos_node.parallel`
writes the list. The upstream runner starts a node per test, and NONOS has
no fork, so `test/run-parallel.js` runs each test in a Worker of its own,
one after the other, and judges it as tools/test.py in the Node tree judges a process.
`test/node-test.steps` drives a booted image through `node --version`,
`process.versions.v8`, the jitless check and the subset.

The rule keeps tests that watch files, make links or change owners. The C
library has no case for `inotify_init1`, `link` and `symlink` are EPERM, and
`chown` and `fchown` to another owner are EPERM (see libuv above), so those
tests are predicted to fail;
the list does not mark which they are.

## What is not built

- No node has been built from `build-node.sh`, for either machine, and no
  part of it has run on a booted NONOS. The capsule that carries node and
  the packages drive with the test tree are not part of this directory.
- **Memory.** V8 reserves address space with a PROT_NONE mapping and
  commits parts of it with `mprotect`, which the C library serves for a
  range it mapped PROT_NONE. It gives memory back with a fixed PROT_NONE
  mapping over a live range (`OS::DecommitPages` in
  `deps/v8/src/base/platform/platform-posix.cc`). The C library now serves
  that call when the range lies in ranges it mapped from one MkMmap range:
  it unmaps the range and maps it again zeroed and PROT_NONE at the same
  address, under the lock every mmap, munmap and mprotect of the process
  takes, so no other thread is handed the range in between
  ([`userland/nonos_musl/overlay/src/nonos/map.c:47`](../nonos_musl/overlay/src/nonos/map.c#L47 "replace")).
  A decommitted range is PROT_NONE to the library again, so a later commit
  by `mprotect` is served too. Still refused: a fixed mapping over a range
  not all from one MkMmap range (ENOMEM). `mprotect` of a writable range
  back to PROT_NONE is served by MkMprotect, which keeps the frames and
  their contents
  ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")). A thread that
  reads the range while it is replaced faults, where on Linux it reads the
  old or the new pages. A PROT_NONE mapping on NONOS is backed by frames,
  so a reservation costs its size. These are host tests of the C library
  against a fake kernel (`userland/nonos_musl/test/fake`), a prediction
  until a booted run.
- **Child processes.** `child_process` goes through `uv_spawn`, which
  forks. On NONOS it needs a `posix_spawn` path in libuv, and reaches signed
  capsules only.
