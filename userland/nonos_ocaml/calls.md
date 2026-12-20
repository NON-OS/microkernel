# nonos_ocaml: how the OCaml runtime meets the calls of NONOS

How the programs the cross compiler of [`README.md`](README.md) makes are
answered on NONOS: the runtime of OCaml 5 is C over the C library, and the
code ocamlopt writes calls the runtime and never the kernel, so every
request goes through a C library function and from there through
`__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:731`](../nonos_musl/overlay/src/nonos/sys.c#L731 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno. Nothing on this page comes from a booted run; the call probe
(`test/host.sh`) is a prediction.

## Domains and threads

| Part of OCaml | On NONOS |
|---|---|
| `Domain.spawn` | a pthread of the C library (`caml_plat_thread_create`, `runtime/domain.c:1512` of the release), which the C library starts with MkThreadSpawn ([`overlay/src/thread/clone.c:18`](../nonos_musl/overlay/src/thread/clone.c#L18 "__clone")); `Domain.join` waits on a condition variable over the futex of the C library |
| the backup thread of a domain | a second pthread of each domain, started the first time the domain blocks (`runtime/domain.c:1249`) |
| `Thread.create` (systhreads) | a pthread (`otherlibs/systhreads/st_pthreads.h:41`); the tick thread that asks the running thread to yield is one more, which sleeps 50 ms with `nanosleep` ([`sys.c:649`](../nonos_musl/overlay/src/nonos/sys.c#L649 "SYS_nanosleep")) and sets a flag, no signal |
| `Mutex`, `Condition`, `Semaphore`, `Atomic` | the pthread locks of the C library over MFTW/MFTK, and the atomic instructions of the machine |
| `Domain.recommended_domain_count` | `sysconf(_SC_NPROCESSORS_ONLN)`, which the C library answers from the CPU count of MkProcStat ([`sys.c:582`](../nonos_musl/overlay/src/nonos/sys.c#L582 "do_sched_getaffinity")) |
| the minor heaps | one range the runtime reserves at start for the most domains it allows, 2 MiB each; NONOS maps every page of a range at once, `PROT_NONE` as well (`src/syscall/microkernel/memory/mmap.rs:48`), and the default of 128 domains would take 256 MiB. A program asks for fewer with `OCAMLRUNPARAM=d=N`; `ocaml-test` sets `d=16` (`suite/ocaml.h`) |
| the stacks of fibers and effects | heap memory of the runtime, grown by the runtime; a stack past its limit raises `Stack_overflow` with no signal (`runtime/fiber.c:347`) |

## Processes and signals

| Part of OCaml | On NONOS |
|---|---|
| `Unix.fork`, `Unix.execv` and the other `exec` calls | ENOSYS ([`sys.c:712`](../nonos_musl/overlay/src/nonos/sys.c#L712 "SYS_fork")): `Unix_error (ENOSYS, ...)` |
| `Unix.create_process`, `Unix.open_process_args` | `posix_spawn` of the C library (`HAS_POSIX_SPAWN` of the build), over MkProcSpawn (`userland/nonos_musl/README.md`, the `posix_spawn` row); not run by `ocaml-test` |
| `Sys.command`, `Unix.system`, `Unix.open_process` | `/bin/sh -c`, which a development image answers with the Terminal command language of `userland/capsule_sh` and no other program (`userland/nonos_musl/README.md`, the `popen, system` row) |
| `Unix.kill` | to itself, delivered by the C library; to another process, `SIGINT`, `SIGTERM` or `SIGKILL` by MK_KILL and any other signal ENOSYS; to a process group ENOSYS ([`sys.c:465`](../nonos_musl/overlay/src/nonos/sys.c#L465 "do_kill")) |
| a fault in C code (a segmentation fault) | the C library delivers only a signal a thread raises at itself (`userland/nonos_musl/README.md`, the `raise` row), so a handler of `Sys.sigsegv` is not run for a fault |
| `Unix.map_file` | `mmap` of a file is ENODEV unless it is private and not executable, which is a copy ([`map_file.c:62`](../nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV")) |
| `mremap` | ENOSYS ([`sys.c:631`](../nonos_musl/overlay/src/nonos/sys.c#L631 "SYS_mremap")): the `realloc` of musl copies instead; the probe meets it in `ocaml-test` |
| `Dynlink` of native code | not built (`README.md`) |

`exit` ends the threads the calling thread started, not those other
threads started (`userland/nonos_musl/README.md`): a program that leaves a
domain running when the main one exits is not ended whole.
