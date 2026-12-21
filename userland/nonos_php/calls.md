# nonos_php: how PHP meets the calls of NONOS

How the PHP of [`README.md`](README.md) is answered on NONOS, and which
calls of the C library it makes. Nothing on this page comes from a booted
run.

## How it runs

PHP is C over the C library, so a PHP program on NONOS makes no call of
its own: every request goes through a C library function, and from there
through `__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:756`](../nonos_musl/overlay/src/nonos/sys.c#L756 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno.

| Part of PHP | On NONOS |
|---|---|
| memory | the Zend allocator takes 2 MiB chunks of anonymous memory with `mmap`; `mremap` is ENOSYS ([`sys.c:656`](../nonos_musl/overlay/src/nonos/sys.c#L656 "SYS_mremap")), so a huge block that grows is copied |
| files mapped | `mmap` of a file is ENODEV unless it is private and not executable, which is a copy ([`map_file.c:62`](../nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV")); the streams of PHP then read the file instead |
| `exec`, `shell_exec`, `system`, `popen`, `proc_open` | `fork`, `clone` and `execve` are ENOSYS ([`sys.c:738`](../nonos_musl/overlay/src/nonos/sys.c#L738 "SYS_fork")): each returns false (`test/host.sh` runs each under the probe) |
| `dl()` and shared extensions | not built: no `dlopen` is linked |
| `set_time_limit`, `max_execution_time` | PHP arms the limit with `setitimer` of `ITIMER_PROF`, a timer of CPU time the C library refuses with ENOSYS ([`itimer.c:33`](../nonos_musl/overlay/src/nonos/itimer.c#L33 "refused")); the CLI default of 0 arms nothing |
| the stack limit of the engine | PHP reads the stack of the main thread from `/proc/self/maps`; where that fails it takes the stack as 8 MiB, less 32 KiB, below where the request starts (`Zend/zend_call_stack.c` of the release). The NONOS user stack is 2 MiB ([`sys.c:571`](../nonos_musl/overlay/src/nonos/sys.c#L571 "RLIMIT_STACK")): a limit set with `zend.max_allowed_stack_size` holds, the default one may not |
| sockets, `fsockopen`, the built-in web server | linked, answered by the socket calls of the C library; no test here uses them |

## What the C library is asked

The objects linked into `php` (`libphp.a`, the objects of `sapi/cli` and
`libz.a`) name 284 symbols they do not define on x86_64 and 282 on
aarch64 (counted with `llvm-nm -u` less `llvm-nm --defined-only` over those
files). Every x86_64 one is defined in the NONOS `libc.a`. On aarch64 one
more is a compiler builtin, `__trunctfdf2` (`long double` to `double`),
which `nonos-cc` links from `libnonos_c_rt.a`.

`php-test` of the host build (`suite/host.sh`), over its 6936 cases, makes
37 different Linux calls (counted with `strace -f -c`): access,
arch_prctl, brk, chdir, close, dup, dup2, execve, fcntl, flock, fstat,
ftruncate, getcwd, getpid, getrandom, ioctl, lseek, lstat, madvise, mkdir,
mmap, mprotect, mremap, munmap, open, prctl, prlimit64, read, readv,
rt_sigaction, rt_sigprocmask, set_tid_address, stat, umask, unlink, write
and writev. `__nonos_syscall` has a case for each, and the call probe
(`userland/nonos_lua/test/probe.sh`) leaves none without one. Under the
probe, as last run before a private file mapping was served, two of them
were refused: `mmap` of a file (ENODEV) and `mremap` (ENOSYS); every
record stayed that of the plain run. The one `execve` is
the start of the program, which the probe lets through.

Tests outside the list meet three calls with no case under the probe:
`getpriority` and `setpriority` (`proc_nice`), which the C library now
answers as nice 0 (`prio.c`), and `chroot`, now EPERM, which
`Zend/tests/arginfo_zpp_mismatch.inc` calls with every other function.

What the probe cannot show:

- The probe copies the bare ENOSYS cases and two refusals by argument
  (`userland/nonos_lua/test/rules.h`). Any other answer of NONOS goes
  through to Linux unseen: the stack of the main thread above is one.
- The probe runs the host build, on the stock musl, not the NONOS
  program; nothing here runs a NONOS program.
