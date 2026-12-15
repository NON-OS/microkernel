# nonos_perl: how Perl meets the calls of NONOS

How the Perl of [`README.md`](README.md) is answered on NONOS, and which
calls of the C library it makes. Nothing on this page comes from a booted
run.

## How it runs

Perl is C over the C library, so a Perl program on NONOS makes no call of
its own: every request goes through a C library function, and from there
through `__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:746`](../nonos_musl/overlay/src/nonos/sys.c#L746 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno.

| Part of Perl | On NONOS |
|---|---|
| memory | `malloc`, `realloc` and `free` of the C library (`usemymalloc` is off); `mremap` is ENOSYS ([`sys.c:647`](../nonos_musl/overlay/src/nonos/sys.c#L647 "SYS_mremap")), so `realloc` copies |
| XS extensions | linked in (`ext.list`); `XSLoader::load` of any other module dies with `dynamic loading not available in this perl` |
| `fork`, `system`, `qx`, `exec`, `open` with `-\|` | `fork` and `execve` are ENOSYS ([`sys.c:728`](../nonos_musl/overlay/src/nonos/sys.c#L728 "SYS_fork")): `fork` returns undef, `system` -1, `qx` undef, `open` and `exec` false, each with `$!` ENOSYS (`test/host.sh` runs each under the probe) |
| `getppid` | 0 ([`sys.c:632`](../nonos_musl/overlay/src/nonos/sys.c#L632 "SYS_getppid")) |
| `alarm` | `alarm` of the C library is `setitimer`, which has no case and answers ENOSYS ([`sys.c:733`](../nonos_musl/overlay/src/nonos/sys.c#L733 "default")): no alarm is delivered |
| `times` | `times` has no case either; perl does not read the error, and the four numbers are not measured |
| `$0 =` | `prctl` answers EINVAL ([`sys.c:726`](../nonos_musl/overlay/src/nonos/sys.c#L726 "SYS_prctl")); perl ignores it |
| `$^X` | `readlink` of `/proc/self/exe` fails, there are no links ([`userland/nonos_musl/overlay/src/nonos/fd.c:2124`](../nonos_musl/overlay/src/nonos/fd.c#L2124 "SYS_readlink")); perl takes `argv[0]` |
| CPU-time clocks (`Time::HiRes`) | `clock_gettime` answers EINVAL for any clock but the wall and monotonic ones ([`sys.c:81`](../nonos_musl/overlay/src/nonos/sys.c#L81 "No per-process")) |
| files mapped | `mmap` of a file is ENODEV ([`map.c:75`](../nonos_musl/overlay/src/nonos/map.c#L75 "nothing maps a file")); `PerlIO::mmap` is not built |

## What the C library is asked

The objects linked into `perl` (`perlmain.o`, `libperl.a` and the archives
of the static extensions) name 356 symbols they do not define on x86_64
and 354 on aarch64 (counted with `llvm-nm -u` less `llvm-nm
--defined-only` over those files). Every x86_64 one is defined in the NONOS
`libc.a`. On aarch64, `long double` arithmetic adds five compiler
builtins (`__addtf3` and the like), which `nonos-cc` links from
`libnonos_c_rt.a` (built by `userland/nonos_musl/build.sh` from the
pinned Rust toolchain), the stack guard is a variable
(`__stack_chk_guard`), and eight math functions (`ceil`, `floor` and the
like) are compiled in place.

`perl` of the host build, over the 187 files of `test/records/`, makes 42
different Linux calls (counted with `strace`, the calls of perl itself):
arch_prctl, brk, chdir, chmod, chown, close, dup2, execve, exit_group,
fcntl, fork, fstat, getcwd, getdents64, getegid, geteuid, getgid, getpid,
getuid, ioctl, lseek, lstat, mkdir, mmap, mremap, munmap, open, pipe2,
prctl, read, readlink, rmdir, rt_sigaction, rt_sigprocmask, select,
set_tid_address, stat, truncate, unlink, utimensat, wait4 and write.
`__nonos_syscall` has a case for each, and the call probe
(`userland/nonos_lua/test/probe.sh`) leaves none without one. Under the
probe two of them are refused: `fork` (ENOSYS), where a test tries a child
and skips, and `mremap` (ENOSYS). The one `execve` of each run is the start
of the program, which the probe lets through.

Files of `op/`, `re/` and `uni/` outside the lists meet four calls with no
case under the probe: `setitimer` (`alarm`, and the watchdog of `t/test.pl`),
`times`, `getpriority` and `rt_sigreturn` (the signal return of the stock
musl, in `op/signame_canonical.t`).

What the probe cannot show:

- The probe copies the bare ENOSYS cases and two refusals by argument
  (`userland/nonos_lua/test/rules.h`). Any other answer of NONOS goes
  through to Linux unseen: `getppid`, `prctl` and `readlink` above answer
  otherwise on NONOS.
- The probe runs the host build, on the stock musl, not the NONOS
  programs; nothing here runs a NONOS program.

