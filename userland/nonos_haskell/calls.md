# nonos_haskell: how the GHC runtime meets the calls of NONOS

How the programs the cross compiler of [`README.md`](README.md) makes are
answered on NONOS. The runtime of GHC is C over the C library, and the code
GHC writes calls the runtime and the C library, never the kernel, so every
request goes through a C library function and from there through
`__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c`](../nonos_musl/overlay/src/nonos/sys.c "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno. Nothing on this page comes from a booted run; the call probe of
`test/run.sh` is a prediction.

## The runtime features, on and off

| Part of the runtime | On NONOS |
|---|---|
| the threaded runtime (`-threaded`) | on, with one capability: an unregisterised runtime is built without SMP (hadrian passes `-DNOSMP` where the target has no SMP, and an unregisterised target has none), so `+RTS -N` is refused and Haskell threads run one at a time. Its OS threads (a bound thread, a safe foreign call, the tick) are pthreads of the C library, which starts each with MkThreadSpawn ([`overlay/src/thread/clone.c`](../nonos_musl/overlay/src/thread/clone.c "__clone")); locks and condition variables are over the futex of the C library |
| the plain runtime | on: one capability; it still starts the tick thread below |
| the tick (context switches, the idle GC) | on, by timerfd: the release picks `rts/posix/ticker/TimerFd.c` where `<sys/timerfd.h>` is found (`rts/posix/Ticker.c`), a pthread that polls a timerfd and a pipe. The C library keeps the timerfd itself ([`overlay/src/nonos/timer.c`](../nonos_musl/overlay/src/nonos/timer.c "timerfd")), to the millisecond. `timer_create` is refused with ENOSYS (`sys.c`, the header) and is never called: the timerfd ticker is chosen first |
| signals | off but for those a thread raises at itself: the runtime installs its handlers of SIGINT, SIGPIPE and the others with `sigaction`, which the C library keeps, and the C library delivers only a signal a thread raises at itself (`sys.c`, the header): a signal from another process reaches no handler of the runtime; `System.Posix.Signals` (the `unix` library) is not built |
| the large address space | off (`hadrian.settings`): the runtime of x86_64 Linux reserves 1 TiB at its start, and NONOS maps every page of a range at once, `PROT_NONE` as well (`src/syscall/microkernel/memory/mmap.rs:48`). The runtime takes its heap a megablock (1 MiB) at a time with `mmap` and gives it back with `munmap` |
| `madvise` | answered with 0 and not acted on (`sys.c`, `SYS_madvise`): memory the runtime advises away stays mapped |
| CPU time | off: NONOS keeps no CPU time, and `clock_gettime` of `CLOCK_PROCESS_CPUTIME_ID` and `CLOCK_THREAD_CPUTIME_ID` is EINVAL (`sys.c`, `do_clock_gettime`). The runtime asks the first at its start and ends when it fails (`rts/posix/GetTime.c`, `getProcessCPUTime`); the runtime is built with `BE_CONSERVATIVE` (`hadrian.settings`), so it takes that time from `getrusage`, which NONOS answers with zeros. `+RTS -s` and the other statistics ask the thread clock and end the program; `System.CPUTime.getCPUTime` throws |
| the IO manager | threaded: epoll and an eventfd, both kept by the C library ([`epoll.c`](../nonos_musl/overlay/src/nonos/epoll.c "epoll"), [`eventfd.c`](../nonos_musl/overlay/src/nonos/eventfd.c "eventfd")); plain: `select` of the C library ([`poll.c`](../nonos_musl/overlay/src/nonos/poll.c "select")) |
| `foreign import ccall "wrapper"` (a C function pointer made at run time) | off: libffi makes the code of a closure in memory that is written and then run, and NONOS refuses a mapping both writable and executable with EINVAL ([`map.c`](../nonos_musl/overlay/src/nonos/map.c "WX")); the static trampolines of libffi map a file of code twice, which NONOS cannot (`libffi.sh`) |
| `foreign import ccall` of a C function, `foreign export` | on: a call of the C library or of a C object linked in; `haskell-test` calls its Haskell cases through `foreign export` |
| GHCi, Template Haskell, the dynamic linker of the runtime | off: NONOS has no shared object and no dynamic loader, and a cross compiler runs no code of the target |
| the number of processors (`-N`, `getNumProcessors`) | `sched_getaffinity`, which the C library answers from the CPU count of MkProcStat (`sys.c`, `do_sched_getaffinity`) |

## Processes

| Part of the libraries | On NONOS |
|---|---|
| `forkProcess`, `executeFile` | ENOSYS (`sys.c`: no fork, no exec in place) |
| `System.Process` | not built: the `process` library is not among the libraries of `build.sh` |
| `exitWith` | the runtime ends its capabilities and calls `exit` of the C library |
