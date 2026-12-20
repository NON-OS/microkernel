# The gaps of NONOS the remaining runtimes meet

Part of the [native runtimes plan](native-runtimes-plan.md). This page
lists what the NONOS C library and kernel refuse that a runtime of R,
Swift, Dart, .NET or Julia asks for, and which runtime asks. It is for a
reviewer checking that each route on the other pages is possible as
written.

## What is refused

| Gap | What NONOS does | Source |
|---|---|---|
| Memory both writable and executable | MkMmap refuses it, and the C library refuses it before asking | [`src/syscall/microkernel/memory/consts.rs:44`](../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused"), [`userland/nonos_musl/overlay/src/nonos/map.c:37`](../../userland/nonos_musl/overlay/src/nonos/map.c#L37 "WX(prot)") |
| A change of protection of a live mapping | MkMprotect changes the pages of the caller in place and keeps what they hold; execute gained, write on a page that runs, the RELRO span, the clock page, surfaces and device windows are refused `EACCES` before any page changes | [`src/syscall/microkernel/memory/protect_rule.rs:87`](../../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal") |
| Code written, then made executable | execute gained is refused, and execute on a range the C library mapped `PROT_NONE` maps it again zeroed, so written code never runs | [`src/syscall/microkernel/memory/protect_rule.rs:91`](../../src/syscall/microkernel/memory/protect_rule.rs#L91 "bits.exec"), [`userland/nonos_musl/overlay/src/nonos/protect.c:46`](../../userland/nonos_musl/overlay/src/nonos/protect.c#L46 "__nonos_map_remap") |
| A large reservation | MkMmap maps every page of a range at once, `PROT_NONE` as well, so a reserved range costs its memory | [`src/syscall/microkernel/memory/mmap.rs:49`](../../src/syscall/microkernel/memory/mmap.rs#L49 "pages") |
| A signal to another process | not delivered: the C library delivers what a thread raises at itself, and one another thread of the process sends as the call the target is in returns | [`userland/nonos_musl/overlay/src/nonos/sig.c:3`](../../userland/nonos_musl/overlay/src/nonos/sig.c#L3 "NONOS delivers no signal to a native process") |
| `membarrier` | ENOSYS for every command, `QUERY` too, as a kernel built without it | [`userland/nonos_musl/overlay/src/nonos/sys.c:735`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L735 "SYS_membarrier") |
| NUMA memory policy: `get_mempolicy`, `set_mempolicy`, `mbind`, `migrate_pages`, `move_pages` | ENOSYS, as a kernel built without NUMA | [`userland/nonos_musl/overlay/src/nonos/memlock.c:65`](../../userland/nonos_musl/overlay/src/nonos/memlock.c#L65 "SYS_get_mempolicy") |
| `fork`, `vfork`, `exec` in place | ENOSYS; `posix_spawn` of a program the store carries is served | [`userland/nonos_musl/docs/mapping.md:50`](../../userland/nonos_musl/docs/mapping.md#L50 "fork, vfork, exec in place"), [`userland/nonos_musl/docs/mapping.md:41`](../../userland/nonos_musl/docs/mapping.md#L41 "posix_spawn") |
| `mmap` of a file, shared or executable | ENODEV; a private mapping is a copy of the file taken at the call | [`userland/nonos_musl/docs/mapping.md:82`](../../userland/nonos_musl/docs/mapping.md#L82 "mmap of a file") |
| A shared object | the C library is static: `dlopen` fails and makes no call | [`userland/nonos_erlang/calls.md:43`](../../userland/nonos_erlang/calls.md#L43 "dlopen") |
| A program over 16 MiB | the kernel loads no larger program image; data travels as a pack in the store | [`src/syscall/microkernel/capsule_load/bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"), [`mk/42-store-java-test.mk:14`](../../mk/42-store-java-test.mk#L14 "NONOS_STORE_JAVA_TEST_ENTRIES") |

Threads, futexes, epoll, eventfd, timerfd, `sigaltstack` and a signal a
thread raises at itself are served (`userland/nonos_musl/README.md`, the
table of what is served). Every runtime below relies on them.

## Which runtime meets which gap

| Gap | R | Swift | Dart AOT | .NET NativeAOT | Julia |
|---|---|---|---|---|---|
| writable and executable, code made at run time | no | no | no | no; yes for CoreCLR and the Mono JIT | yes: every method not in the system image is compiled by LLVM at run time |
| a change of protection of a live page | no | no | no | yes: the fallback of `FlushProcessWriteBuffers` when `membarrier` fails | yes: the GC safepoint page is turned `PROT_NONE` to stop threads |
| a large reservation | no | no | only with compressed pointers, which the build sets off | yes: the GC reserves its region range at start | yes: the GC and the pool allocator |
| a signal to another thread | no | no: the backtracer is built off | the sampling profiler only, off | yes: the GC suspends a thread running managed code by a signal | yes: GC, profiler and the safepoint fault |
| `membarrier` | no | no | no | yes | no |
| `fork`, `exec` | `parallel::mcfork`, `pipe()`, `system(timeout=)`; `Rscript` execs `R` | `Process` of Foundation | `Process.run` of `dart:io` | `Process.Start` | `run` |
| `mmap` of a file | no | no | the ELF snapshot loader; the assembly snapshot avoids it | no | the system image |
| a shared object | the base packages and modules are loaded with `dlopen` | no, statically linked | no | no | `libjulia-internal`, the codegen and the system image |
| 16 MiB | the installed library travels as a pack | Foundation with ICU data does not fit | the program fits; the test snapshots travel as a pack | fits for one test program | does not fit |

The NONOS column above cites the tree. The runtime columns are read from
the upstream release sources of each language, not from code in this tree;
the first unit of each language checks them again on its pinned release
and its call probe.

## What would change the kernel

A JIT needs memory that is written as data and then run as code. NONOS has
no such mapping: the only way is a kernel operation that maps the same
frames twice, once writable and once executable, or that changes a live
page from writable to executable. Both are a change of the trust path, so
both need an ADR before any code, as ADR 0002 was for redirecting a thread
(`adr/0002-thread-redirect.md`).

A thread takes a signal another thread sends as the library call it is in
returns (`adr/0007-thread-signals.md`); one that never calls the library
needs the kernel to move a computing thread.
ADR 0002 proposes `MkThreadRedirect` for `pthread_cancel`; a signal to
another thread on top of it is not in that ADR and would widen its scope,
which is a second trust-path decision.

## Why

Each route is chosen so that the runtime meets only gaps the C library
answers today or the build machine answers before the program reaches
NONOS. A route that needs a kernel change is listed with its ADR and is
not costed as a unit until that ADR is accepted.
