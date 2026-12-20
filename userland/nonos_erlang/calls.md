# nonos_erlang: how the BEAM emulator meets the calls of NONOS

How the emulator of [`README.md`](README.md) is answered on NONOS: the
emulator is C over the C library, and the beam code it runs reaches the
machine only through the emulator, so every request goes through a C
library function and from there through `__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:731`](../nonos_musl/overlay/src/nonos/sys.c#L731 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno. Nothing on this page comes from a booted run. The call probe of
`userland/nonos_lua/test/probe.sh` does not run the emulator: the stock
musl of the reference starts its threads with `clone`, which the probe
refuses as the NONOS C library does.

## Threads, time and memory

| Part of the emulator | On NONOS |
|---|---|
| the schedulers, the dirty schedulers, the async and aux threads | pthreads of the C library (`erts/lib_src/pthread/ethread.c` of the release), which the C library starts with MkThreadSpawn ([`overlay/src/thread/clone.c:18`](../nonos_musl/overlay/src/thread/clone.c#L18 "__clone")) |
| the count of schedulers | `sysconf(_SC_NPROCESSORS_ONLN)` and `sched_getaffinity`, which the C library answers from the CPU count of MkProcStat ([`sys.c:708`](../nonos_musl/overlay/src/nonos/sys.c#L708 "SYS_sched_getaffinity")) |
| locks, condition variables, `ethr_event` | the futex of the C library ([`sys.c:662`](../nonos_musl/overlay/src/nonos/sys.c#L662 "SYS_futex")) and the atomic instructions of the machine; `erlang-test` asks no scheduler to spin while it waits (`+sbwt none`, `suite/runner.c`) |
| monotonic and system time, timers | `clock_gettime` ([`sys.c:633`](../nonos_musl/overlay/src/nonos/sys.c#L633 "SYS_clock_gettime")), at millisecond resolution; the CPU-time clocks are answered to the nanosecond from the time the kernel keeps ([`cputime.c`](../nonos_musl/overlay/src/nonos/cputime.c "__nonos_cpu_clock")), but `config.nonos` still answers `clock_gettime_cpu_time=no`, written when they were EINVAL, and the runtime has not been built again without it |
| the carriers of the allocators | anonymous `mmap` and `munmap` ([`sys.c:627`](../nonos_musl/overlay/src/nonos/sys.c#L627 "SYS_mmap")); NONOS maps every page of a range at once, `PROT_NONE` as well (`src/syscall/microkernel/memory/mmap.rs`), so the 1 GiB the literal area reserves by default would take 1 GiB of memory: `erlang-test` reserves 64 MiB (`+MIscs 64`, `suite/runner.c`) |
| the alternate signal stack | `sigaltstack` ([`sys.c:682`](../nonos_musl/overlay/src/nonos/sys.c#L682 "SYS_sigaltstack")); `config.nonos` answers `linux_usable_sigaltstack=yes` |

## Input, output and the network

| Part of the emulator | On NONOS |
|---|---|
| the check of input and output | `poll` ([`poll.c:477`](../nonos_musl/overlay/src/nonos/poll.c#L477 "SYS_poll")) over a wake-up pipe ([`fd.c:2196`](../nonos_musl/overlay/src/nonos/fd.c#L2196 "SYS_pipe")); kernel poll is not built (`--disable-kernel-poll`) |
| `file`, `prim_file` | the file calls of the C library over the file services (`fd.c`) |
| the standard output, `user` | `write` on descriptor 1 through `prim_tty`, with no terminal library (`--without-termcap`) |
| `gen_tcp`, `gen_udp` (`inet_drv`) | the sockets of the C library (`sock.c`); `erlang-test` holds no NETWORK capability (`userland/capsule_erlang_test/Capsule.mk`) and runs no case that uses the network (`tools/nonos_erlang/select.py`), and nothing here measures what a socket answers there |
| `socket` (the socket NIF) | not built (`--disable-esock`) |
| host names | `inetrc` with `{lookup, [file]}` (`suite/inetrc`): the emulator never starts `inet_gethost`, the port program that resolves names on Linux |

## Processes and shared objects

| Part of the emulator | On NONOS |
|---|---|
| the forker, which starts `erl_child_setup` at boot | `fork` is ENOSYS ([`sys.c:712`](../nonos_musl/overlay/src/nonos/sys.c#L712 "SYS_fork")); with `forker.patch` the emulator keeps that errno and goes on, where the release would end with "erl_child_setup closed" |
| `open_port({spawn, ...})`, `open_port({spawn_executable, ...})` | `{error, enosys}` from the errno the forker kept (`forker.patch`, `spawn_start`) |
| `os:cmd` | `error:badarg` with the cause `{open_port, enosys}` |
| `erl_ddll`, `erlang:load_nif` of a file | the static C library has no dynamic loader: `dlopen` fails with "Dynamic loading not supported" and makes no call, so `{error, ...}` (`test/refused.expected`) |
| `halt`, `init:stop` | `exit_group` ([`sys.c:613`](../nonos_musl/overlay/src/nonos/sys.c#L613 "SYS_exit_group")) |

`test/run.sh` runs `test/refused.erl` on the Erlang of `host.sh` with
`fork` and `vfork` answered ENOSYS (`strace -e inject`), as the NONOS C
library answers them, and holds its lines to `test/refused.expected`: each
start of a program is refused, each load of a shared object fails, and the
emulator goes on to start a process after them.
