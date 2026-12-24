# The system call layer

This page is for a developer who wants to know what a native program in any language can ask of NONOS, and what it is told when the answer is no. Three layers reach the kernel: the NONOS C library, the Rust std platform layer and the Go port. Every other runtime on these pages is a program of the C library, so it meets the kernel only through the first.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    c[C, C++, Zig, Python, JS, WASM, Java, Ruby, Perl, PHP, OCaml, Erlang, Lua] -->|Linux-numbered call| sys[__nonos_syscall]
    zig[Zig std raw calls] -->|patched syscallN| sys
    sys -->|file, socket, poll, timer routes| svc[vfs_pool, net.sockets, net.dns]
    sys -->|__nonos_trap| k[kernel Mk calls]
    rust[Rust std] -->|trap| k
    go[Go runtime and syscall] -->|seven entries| k
```

## The C library: `__nonos_syscall`

musl asks for Linux-numbered system calls through the inlines of `syscall_arch.h`. On NONOS each inline is a call of `__nonos_syscall`, not a trap ([`userland/nonos_musl/overlay/arch/x86_64/syscall_arch.h:12-14`](../../../userland/nonos_musl/overlay/arch/x86_64/syscall_arch.h#L12-L14 "__nonos_syscall"); the aarch64 file is the same, [`userland/nonos_musl/overlay/arch/aarch64/syscall_arch.h:14`](../../../userland/nonos_musl/overlay/arch/aarch64/syscall_arch.h#L14 "__nonos_syscall")). The numbers are an internal seam: no program sees them, and a call made with `syscall(2)` takes the same path.

`__nonos_syscall` answers the two calls musl makes before the thread pointer exists, then hands every other number to `dispatch` ([`userland/nonos_musl/overlay/src/nonos/sys.c:755-767`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L755-L767 "__nonos_syscall")). `dispatch` asks eight files in order, files, sockets, poll, timers, epoll, event counters, hints and memory locks; the first that knows the number answers it ([`userland/nonos_musl/overlay/src/nonos/sys.c:621-633`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L621-L633 "routes")). The rest it answers itself, and a number nobody knows is ENOSYS ([`userland/nonos_musl/overlay/src/nonos/sys.c:742-743`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L742-L743 "default")).

The one instruction that enters the kernel is `__nonos_trap`: `syscall` with the number in rax and the arguments in rdi, rsi, rdx, r10, r8 and r9 on x86_64, `svc #0` with x8 and x0 to x5 on aarch64 ([`userland/nonos_musl/overlay/src/nonos/nonos.h:58`](../../../userland/nonos_musl/overlay/src/nonos/nonos.h#L58 "__nonos_trap")). The numbers it passes are the four-letter tags of the kernel calls, such as `MMAP` and `MTSP` ([`userland/nonos_musl/overlay/src/nonos/nonos.h:24-27`](../../../userland/nonos_musl/overlay/src/nonos/nonos.h#L24-L27 "MK_THREAD_SPAWN")). The generated [system call reference](../../reference/README.md) lists every kernel call and the capability it needs.

The native check of every runtime holds it to this: `tools/nonos-native-check` refuses a program in which a function other than one of the C library holds a `syscall` or `svc` instruction. [`mk/24-nonos-musl.mk:30-34`](../../../mk/24-nonos-musl.mk#L30-L34 "NONOS_NATIVE_CHECKS") names the check of each runtime that the make target runs. With `--pins OUT` the check also writes the address of each trap instruction it held, and `tools/nonos-native-check pins ARCH FILE OUT` adds that table to the stripped program as a note no segment loads, then reads every address back from the bytes of the file ([`tools/nonos_native_check/pins.sh:22`](../../../tools/nonos_native_check/pins.sh#L22 "usage")); the kernel does not read the note yet ([ADR 0008](../../../adr/0008-trap-origin-pin-plan.md)).

## Rust std and Go

Rust std does not go through the C library. Its platform layer traps with the same registers as `__nonos_trap` in one function, `trap` ([`toolchain/nonos-std/sys/pal/nonos/trap.rs:34`](../../../toolchain/nonos-std/sys/pal/nonos/trap.rs#L34 "trap")), and reaches the file and network services by IPC. A call std has no meaning for answers `ErrorKind::Unsupported`; [Rust](rust.md) has the list.

The Go port carries its own layer. The runtime and the `syscall` package trap in seven assembly entries on amd64, listed by name in [`userland/nonos_go/test/traps-x86_64.txt:1-7`](../../../userland/nonos_go/test/traps-x86_64.txt#L1-L7 "runtime.nonosSyscall6.abi0"), and in six on arm64. The native check refuses a trap anywhere else. [Go](go.md) has the rest.

## Refused, with the errno

Each row is a refusal of the C library, the errno it answers, and the code that answers it. A program in any language on the C library gets the same answer.

| Call | errno | Why | Code |
|---|---|---|---|
| `fork`, `vfork`, `clone` without a new thread, `execve`, `execveat` | ENOSYS | a process starts from signed files, never as a copy | [`sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| `posix_spawn` without ProcessSpawn | EPERM | the library asks the kernel for the right before the spawn | [`spawn.c:267`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L267 "CAP_PROCESS_SPAWN") |
| `posix_spawn` into a process group, a session or a scheduling class | ENOTSUP | none exist | [`spawn.c:266`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L266 "ENOTSUP") |
| a signal to a process group, or a signal other than INT, TERM or KILL to another process | ENOSYS | no signal reaches a native process from outside; INT, TERM and KILL end it through MkKill | [`userland/nonos_musl/overlay/src/nonos/sys.c:489-499`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L489-L499 "do_kill") |
| SIGKILL or a signal musl keeps (32 to 34) to another thread, but a cancel; SIGSTOP to one; a 33rd queued real-time signal | ENOSYS; EPERM; EAGAIN | one thread alone cannot be killed or stopped; any other signal is taken by the target as its outermost library call returns (`sig_taken.h`), and a real-time one is queued | [`userland/nonos_musl/overlay/src/nonos/sys.c:527-528`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L527-L528 "SIGKILL") |
| a wait but a futex wait, a sleep, `poll`, `select` or a pipe or Unix socketpair read or write (eventfd, locks, `epoll`, a network socket, `waitpid`, a service call, the console), as a signal from another thread arrives | not ended | the signal is taken as the call returns; no EINTR | [`sig_taken.h:91`](../../../userland/nonos_musl/overlay/src/nonos/sig_taken.h#L91 "__nonos_signal_ends_wait") |
| `setuid`, `setgid` and the calls like them, `chroot` | EPERM | there are no users to become and no root to change; `getuid` is 1000 | [`userland/nonos_musl/overlay/src/nonos/sys.c:719-722`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L719-L722 "SYS_setuid") |
| `setpgid`, `setsid` | EPERM | no process groups or sessions | [`userland/nonos_musl/overlay/src/nonos/sys.c:725-726`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L725-L726 "SYS_setsid") |
| `link` and `linkat` | EPERM | the store has no hard links; `symlink`, `readlink` and their `at` forms are served | [`userland/nonos_musl/overlay/src/nonos/fd.c:2007-2010`](../../../userland/nonos_musl/overlay/src/nonos/fd.c#L2007-L2010 "SYS_linkat") |
| `chown` and its forms, to an owner or group other than the one every file has | EPERM | there are no owners to change to; the same owner, or -1, is taken | [`chown.c:41-42`](../../../userland/nonos_musl/overlay/src/nonos/chown.c#L41-L42 "EPERM") |
| a socket other than AF_INET, or of a type other than stream and datagram | EAFNOSUPPORT, ESOCKTNOSUPPORT | the socket layer is IPv4 TCP and UDP | [`sock.c:334-335`](../../../userland/nonos_musl/overlay/src/nonos/sock.c#L334-L335 "ESOCKTNOSUPPORT") |
| `bind`, `connect`, `listen` on AF_UNIX | EOPNOTSUPP | no Unix-domain namespace: `socketpair` only | [`unix.c:206`](../../../userland/nonos_musl/overlay/src/nonos/unix.c#L206 "socketpair only") |
| `mmap` of a file, shared or executable | ENODEV | a private mapping is served as a copy of the file; a shared one would not see later writes, and a written page never runs | [`map_file.c:62`](../../../userland/nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV") |
| `mmap` writable and executable | EINVAL | MkMmap maps no page both ways | [`map.c:37`](../../../userland/nonos_musl/overlay/src/nonos/map.c#L37 "WX(prot)") |
| `mremap` | ENOSYS | realloc of musl falls back to copying | [`userland/nonos_musl/overlay/src/nonos/sys.c:655`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L655 "SYS_mremap") |
| `io_uring_setup` | ENOSYS | as a kernel built without io_uring | [`userland/nonos_musl/overlay/src/nonos/sys.c:701`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L701 "SYS_io_uring_setup") |
| `membarrier` | ENOSYS | not served | [`userland/nonos_musl/overlay/src/nonos/sys.c:734`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L734 "SYS_membarrier") |
| `setitimer`, `getitimer` of `ITIMER_VIRTUAL` or `ITIMER_PROF` | ENOSYS | timers of CPU time, which no wait of the library watches; `ITIMER_REAL` is served | [`itimer.c:35`](../../../userland/nonos_musl/overlay/src/nonos/itimer.c#L35 "ITIMER_PROF") |
| `prctl` | EINVAL | every option but `PR_SET_NAME` and `PR_GET_NAME`, which keep the name of the calling thread | [`thread_name.c:51`](../../../userland/nonos_musl/overlay/src/nonos/thread_name.c#L51 "return -EINVAL") |
| `RLIMIT_CPU` set to a limit | EINVAL | CPU time is counted, but no limit on it is enforced | [`userland/nonos_musl/overlay/src/nonos/sys.c:596`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L596 "RLIMIT_CPU") |
| SysV IPC, POSIX message queues, `ptrace`, `mount`, `reboot` and every other number with no case | ENOSYS | no NONOS meaning | [`sys.c:7-13`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L7-L13 "ptrace") |

[`userland/nonos_musl/README.md`](../../../userland/nonos_musl/README.md) holds the full table of what each call maps onto, the refusals of the file and socket layers in detail, and the limits that belong to services rather than to the library.

## What a runtime does with a refusal

A runtime that asks for a refused call on its own gets the errno and goes on, or is configured not to ask. CPython and CRuby are configured without `fork`, so `os.fork` and `Kernel#fork` are absent or raise rather than fail at run time ([`userland/nonos_cpython/config.site:21`](../../../userland/nonos_cpython/config.site#L21 "ac_cv_func_fork"), [`userland/nonos_ruby/config.site:9`](../../../userland/nonos_ruby/config.site#L9 "ac_cv_func_fork")). The page of each language names what its runtime leaves out.
