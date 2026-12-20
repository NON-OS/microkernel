# nonos_musl: the NONOS C library

musl 1.2.6 with a native system-call layer and patches for time parsing and
thread names.
C programs run as native NONOS processes: they hold capabilities and talk
to the kernel and to the userland services directly, as Rust std and Go do.
Nothing here runs under the Linux personality.

## How it is put together

- `build.sh [out-dir [arch]]` unpacks the pinned musl release (sha256
  checked; `fetch.sh` asks the musl release host, then the Alpine distfiles,
  and refuses any other bytes), removes the files in `remove.list`, copies `overlay/` over the
  tree, applies `strptime.patch` and `thread-name.patch` (a thread name in
  `struct pthread`), and builds `libc.a`, the crt objects and
  the headers into a sysroot,
  plus `nonos-cc`, which compiles and links a static PIE whose only
  relocations are relative. `arch` is `x86_64` (the default) or `aarch64`.
the code of - musl asks for Linux-numbered system calls through
  `arch/<arch>/syscall_arch.h`. On NONOS those are function calls to
  `__nonos_syscall` (`userland/nonos_musl/overlay/src/nonos/sys.c`), which answers each from NONOS calls
  and services, or refuses it with a fixed errno. The numbers are an
  internal seam only; no program sees them.
- statx (`userland/nonos_musl/overlay/src/nonos/statx.c`) answers from the same lookup as fstatat.
  Its mask names type, mode, links, owner, inode, size and blocks, and the
  access and modification times of a regular file only: the store keeps no
  change or birth time, so neither is in the mask.
- The assembly that made raw Linux system calls is replaced, for each
  architecture: thread creation over MkThreadSpawn, thread exit doing what
  CLONE_CHILD_CLEARTID does, the thread pointer over MkSetTls (the FS base on
  x86_64, TPIDR_EL0 on aarch64), cancellation points. The one trap into the
  kernel (`__nonos_trap`, `userland/nonos_musl/overlay/src/nonos/nonos.h`) uses the registers the std
  layer trap uses: `syscall` with rax and rdi..r9, or `svc #0` with x8 and
  x0..x5. aarch64 has none of the legacy calls of Linux (open, stat, poll, ...),
  which musl never makes there, so their cases are built only where defined.
- `rt/` is the builtins of compiler-rt (the soft 128-bit float helpers musl
  `long double` needs on aarch64) from the compiler_builtins of Rust in the pinned
  toolchain. `build.sh` builds it for aarch64 unless `NONOS_RT` names an
  archive, and `nonos-cc` links it when neither `NONOS_RT` nor clang has one.
- `crt/crt1.c` builds argc/argv/envp/auxv from MKAR and the
  `nonos-start/1` header that MkProcSpawn passes, which the kernel does not
  put on the stack.

## What maps, and onto what

| Area | Backed by |
|---|---|
| files, directories, cwd | vfs_pool (`abi/services.toml [vfs]`); cwd kept in the library |
| stdin, stdout, stderr | MSRD, MSOW |
| IPv4 TCP and UDP | net.sockets (`[sockets]`) |
| pipes, `AF_UNIX` socketpairs | buffers in this process (`pipe.c`, `unix.c`) |
| poll, ppoll, select, pselect | the readiness of each descriptor (`poll.c`) |
| timerfd | counted from the clock in this process (`timer.c`); poll sleeps no later than the next expiry of a timer |
| epoll: create, create1, ctl, wait, pwait, pwait2 | a set kept in this process and waited on by the library poll (`epoll.c`, `epoll_wait.c`): pipes, sockets, timerfds, eventfds and the console; one-shot entries kept; EPOLLET answered as level-triggered, so no edge is lost and an undrained reader is told again; an entry whose descriptor was closed or reused is dropped |
| eventfd, eventfd2 | a 64-bit counter kept in this process (`eventfd.c`): a write adds, a read takes it all or one with EFD_SEMAPHORE, each wakes the other side and a poll or epoll wait on the descriptor; exact, as a spawned program inherits no descriptor, so every user of a counter is a thread of this process |
| futex_wake (futex2) | the futex wake above, for 32-bit words with a non-empty mask (`futex2.c`, __nonos_futex2_wake) |
| futex_wait (futex2) | the FUTEX_WAIT_BITSET wait above, for 32-bit words with a non-empty mask, an absolute time on CLOCK_MONOTONIC or CLOCK_REALTIME; a waiter is woken by any wake of its word, whatever its mask, a spurious wake a futex wait allows (`futex2.c`, __nonos_futex2_wait) |
| futex_requeue (futex2) | the requeue above: the value compared, every waiter on the word woken rather than moved, the count answered at most nr_wake + nr_requeue (`futex2.c`, __nonos_futex2_requeue) |
| futex_waitv | a wait on up to 128 32-bit words (`futex_waitv.c`): the caller says which wake counts it watches, then sleeps on one count of its own that every wake of a watched word moves, so a wake between its look at the words and its sleep is not lost; it answers the index of a woken word, EAGAIN for a word that holds another value, ETIMEDOUT at an absolute time on CLOCK_MONOTONIC or CLOCK_REALTIME, EINTR on a cancel; an asynchronous cancel is held back until the call is over, so no thread leaves it still counted as watching; a wake counts such a waiter in what it answers. Words that share a wake count share its wakes, a spurious return as for every futex wait here; the wake a thread exit makes of its clear-tid word is seen within 20 ms, not at once |
| fadvise64 | a hint: the store keeps files whole, so a valid advice answers 0 (`hints.c`) |
| fallocate, mode 0 | grows the file to the range end through the vfs_pool TRUNCATE, which fills zero bytes the store really holds; a range inside the file is already held (`hints.c`) |
| mlock, mlock2, munlock, mlockall, munlockall | checked as Linux checks them, then 0: NONOS never pages a process out, so its memory is always resident (`memlock.c`); a range not mapped is not refused, as the library keeps no map of what is |
| sysinfo | MkProcStat: time since boot, load averages (11 fractional bits shifted to 16), the memory and free memory in bytes, the process count; swap, shared, buffer and high memory are 0, as NONOS keeps none (`sysinfo.c`) |
| futex for programs that wait on a word themselves (libc++'s atomic wait): `syscall(SYS_futex)` with the operations `<linux/futex.h>` names | the same futex the locks use of the library, over MFTW/MFTK |
| advisory locks: fcntl record and OFD locks, flock | the table of the process (`locks.c`): exact within the process, blind to other processes (below) |
| file times: utimensat, futimens, utimes, utime, futimesat; stat st_atime and st_mtime | vfs_pool SETTIMES and STAT: access and modification set to the millisecond, UTIME_NOW and UTIME_OMIT as Linux reads them; a time before 1970 is EINVAL. The store keeps no change time, so st_ctime is the modification time |
| statvfs, fstatvfs, statfs, fstatfs | vfs_pool USAGE: one store for every path and descriptor; its blocks (4 KiB) the clients' byte budget and the free ones what is left of it, its file nodes the store name ceiling and those not taken. To a caller outside the Linux personality trees the free part is rounded down to 16 MiB |
| `/dev/null`, `/dev/zero`, `/dev/full`, `/dev/random`, `/dev/urandom` | the library, as Linux memory devices 1:3, 1:5, 1:7, 1:8, 1:9: null reads end at once, zero and full read zeros, full refuses writes (ENOSPC), random and urandom read CRND (the source of NONOS never blocks) |
| sendfile, copy_file_range; preadv, pwritev, preadv2, pwritev2 | a read and write loop in the library, with Linux offset rules. The vector calls take each iovec in turn through pread64 and pwrite64 at the offset plus what is done, so the offset never moves ([`userland/nonos_musl/overlay/src/nonos/vectored.c:58`](overlay/src/nonos/vectored.c#L58 "long")); a v2 offset of -1 goes through readv and writev (`userland/nonos_musl/overlay/src/nonos/vectored.c:95`). The checks come in the order of Linux: a negative offset before the descriptor, ESPIPE before the access mode and the iovecs, and no bytes to move answers 0 before the flags are read. Of the v2 flags only RWF_HIPRI, a hint, is taken; every other bit is refused with EOPNOTSUPP (`userland/nonos_musl/overlay/src/nonos/vectored.c:93`). musl pwrite and pwritev ask pwritev2 with RWF_NOAPPEND first, so each pwrite and pwritev takes that refusal, then F_GETFL, then pwrite64 or pwritev; on a descriptor opened with O_APPEND they answer EOPNOTSUPP, as musl does on a kernel without RWF_NOAPPEND |
| getaddrinfo | numeric, `/etc/hosts`, then net.dns (`[dns]`); no own DNS queries |
| threads, mutexes, condition variables | MTSP, MFTW/MFTK, MSTB; a futex wait returns only when woken, the word changes or its time is up, by a count of wakes kept here (the kernel untimed wait returns every 20 ms) |
| `PTHREAD_MUTEX_ROBUST` and priority-inheritance mutexes | the `robust_list` kept here for musl, which walks it itself at thread exit; PI locking made on the futex word here, ownership and owner-died as Linux has them, with no priority to lend (NONOS has none a process sees) |
| pthread_getattr_np of the main thread | the bounds the kernel maps its stack at: 2 MiB up to `USER_STACK_BASE`, every page mapped before the process starts, a guard page below, never moved or grown ([`src/process/userspace/constants.rs:36-38`](../../src/process/userspace/constants.rs#L36-L38 "USER_STACK_BASE"), [`src/kernel_core/process_spawn/user_stack.rs:54`](../../src/kernel_core/process_spawn/user_stack.rs#L54 "allocate_user_stack")), as `overlay/src/nonos/main_stack.h` holds them (`overlay/src/thread/pthread_getattr_np.c`). musl probes for them with mremap, which is refused, from an auxiliary vector that is not on the stack here; `test/fake/run.sh` reads both kernel constants and fails when the header differs, and `test/nonos/main_stack.c` is the booted check: it writes frames down the range to within one page of its low end |
| pthread_cancel | the cancel flag: acted on at the next cancellation point, also while masked (as pthread_cond_wait masks it); a futex wait the thread is in is woken at once and ends with EINTR, and a sleep ends within 20 ms; the waits of the library (a pipe read, poll) are not ended early. Asynchronous cancellation (PTHREAD_CANCEL_ASYNCHRONOUS) acts at the next library call of the thread: a thread computing without calling the library cannot be stopped from outside, which would need the kernel to redirect a running thread |
| memory | MMAP, MUMP (`overlay/src/nonos/map.c`); mprotect over MPRT (`overlay/src/nonos/protect.c`), which changes the pages in place and keeps what they hold, the checks Linux makes first in its order; execute on a range the library mapped PROT_NONE is MUMP then a fresh zeroed MMAP at the same address, as the kernel refuses execute gained |
| mmap with MAP_FIXED over a live anonymous mapping | the library keeps every range it mapped, with its protection and the MkMmap range it came from (`overlay/src/nonos/map_table.c`, at most 1024), and serves a fixed anonymous mapping over a range those cover end to end, all from one MkMmap range, as Linux leaves it: zeroed pages with the new protection. The same protection, writable: zeroed in place, mapped throughout. The same, not writable: left as it is, as it was mapped zeroed and nothing could write it. Another protection: MUMP, then MMAP at the same address. A range mprotect changed is MUMP then MMAP too, as it holds what it held. Every mmap, munmap and mprotect holds one lock of the library (`overlay/src/nonos/map_lock.c`), so between those two calls no other thread is handed the range through the library. That lock is always taken, also after musl stops taking its own locks when all but one thread have left. What is not atomic as on Linux: a thread that touches the range between the two calls faults, a MkMmap made without the library is not held off, and a MMAP the kernel refuses for want of frames leaves the range unmapped and the call ENOMEM. A detached thread forgets the ranges of its stack, under that lock, before it unmaps it (`__unmapself.s`), and a range the kernel maps anew drops any the library still kept there |
| clocks, sleep | MMON, MTMS, futex-timed waits |
| terminal settings (tcgetattr, tcsetattr, tcflush, tcdrain) | kept in the library; a change of ICANON or ECHO is sent to the Terminal as its private mode ?7727 (keys raw) or ?7728 (no echo), as the Linux personality sends them |
| random | CRND |
| posix_spawn, posix_spawnp | MSPN (MkProcSpawn), with the child stdin and output by the stdio routes it sets, MPIN and MOUT for pipes (`spawn.c`) |
| wait for a child, kill a child | MWAT, MKIL |
| popen, system | posix_spawn of `/bin/sh -c`, on a development image (`userland/capsule_sh`): the Terminal command language, its builtins and `read`, no other program; a signal it sends with `kill` reaches no process |
| a signal a thread raises at itself (raise, abort, kill of this process, tkill of this thread), or one another thread of the process sends it (tkill, tgkill, pthread_kill) | delivered here (`sig.c`): pending while masked, delivered before the call that unmasks it returns; one from another thread as the outermost library call of the target returns, ending a futex wait or sleep it is in with EINTR (`sig_taken.h`); the handler with its mask, SA_NODEFER, SA_RESETHAND, SA_SIGINFO and SA_ONSTACK on the sigaltstack; a default that ends the program exits 128 + the signal; no signal frame is built |

## Refused, with the errno and why

| Call | errno | Why |
|---|---|---|
| fork, vfork, exec in place | ENOSYS | NONOS creates processes from signed capsules, never by copying |
| posix_spawn without ProcessSpawn | EPERM | the kernel ends a capsule that calls outside its manifest, so the library asks first (MCCK) |
| posix_spawn with a file, socket, another child pipe or a device other than `/dev/null` as a stream | ENOTSUP | a child has stdin and one output stream; such a stream needs a relay |
| posix_spawn into a process group or session, or a scheduling class | ENOTSUP | none exist |
| a signal to another process, but 0; SIGKILL or a real-time signal to another thread, but pthread_cancel | ENOSYS | no signals reach a native process from outside it, and one thread alone cannot be killed; SIGSTOP to another thread is EPERM |
| link, symlink | EPERM | the store has no links |
| chown to an owner or group other than the one every file has (getuid, 1000); chmod to a mode the store does not keep | EPERM | the nine permission bits of a file or a directory are kept and read back; a file without owner read, a directory without owner read, write and search, and the set-ID and sticky bits are refused, as the store enforces only owner write on a file. A store that reports no mode keeps 0644 and 0444 alone. Native execution still requires the separate launch path |
| setuid and kin | EPERM | there are no users to become; getuid is 1000 |
| AF_INET6, SOCK_RAW | EAFNOSUPPORT, ESOCKTNOSUPPORT | the socket layer is IPv4 TCP/UDP |
| bind, connect, listen, accept on AF_UNIX | EOPNOTSUPP | no Unix-domain namespace: socketpair only |
| socketpair of AF_INET | EOPNOTSUPP | as Linux: IP sockets do not come in pairs |
| SCM_RIGHTS and other ancillary data | EOPNOTSUPP | no descriptor crosses a socketpair |
| res_query and the raw resolver | fails as with no nameserver | net.dns resolves names, not DNS messages |
| RLIMIT_CPU | EINVAL | CPU time is counted, but no limit on it is enforced |
| SysV IPC: msgget, semget, shmget and their ctl and op calls | ENOSYS | they exist to share between processes, and NONOS shares no memory between processes; POSIX semaphores and mutexes work within one |
| sem_open (named semaphores) | ENOSYS | Native file mappings cannot share a named semaphore. Unnamed semaphores work within one process. sem_unlink validates the name and returns ENOENT without removing a file. The two upstream named semaphore tests still fail. shm_open names a file in `/tmp/shm`, made on the first create, as native paths have no `/dev/shm` (`overlay/src/mman/shm_open.c`); its failure was the one case of the upstream `pthread_cancel-points` that failed, as its error report is a cancellation point. |
| a write that would grow a file past 256 MiB | EFBIG | the largest file of the store (capsule_vfs MAX_FILE_BYTES), as Linux answers past the largest file of a filesystem; a seek past it is kept, as Linux keeps one |
| popen, system without a shell | EPERM, or ENOENT with ProcessSpawn | they run a command by `/bin/sh`, which the store of only a development image carries (`userland/capsule_sh`); elsewhere there is no shell to start |
| timerfd on CLOCK_REALTIME_ALARM or CLOCK_BOOTTIME_ALARM | EPERM | as Linux without CAP_WAKE_ALARM: NONOS does not suspend, so there is nothing to wake |
| TFD_TIMER_CANCEL_ON_SET | EOPNOTSUPP | NONOS tells a process of no step of the wall clock, so the timer could not be cancelled by one |
| epoll_ctl on a regular file, a directory, a memory device or another epoll set | EPERM | nothing to watch, as Linux refuses a file with no poll; a set inside a set is not looked into here |
| fallocate with any mode but 0 (keep size, punch a hole, zero, collapse, insert, unshare) | EOPNOTSUPP | the store cannot set space aside past the end or make holes |
| futex_wake, futex_wait, futex_requeue or a futex_waitv entry of 8, 16 or 64-bit words, or with FUTEX2_NUMA | EINVAL | as a kernel with 32-bit futex2 words only and no NUMA futexes |
| futex_waitv with flags, no entry, more than 128 entries, a reserved field set, a value wider than its word, an unaligned word, a clock other than CLOCK_MONOTONIC or CLOCK_REALTIME, or a time out of range | EINVAL | as Linux refuses them, in its order; a null word is EFAULT |
| io_uring_setup | ENOSYS | as a kernel built without io_uring: callers fall back to plain calls |
| membarrier, every command, MEMBARRIER_CMD_QUERY too | ENOSYS | as a kernel built without membarrier: NONOS has no call that makes a barrier on the other cores that run a process (`overlay/src/nonos/sys.c`); the GC of .NET reads it as no barrier call and takes its fallback |
| get_mempolicy, set_mempolicy, mbind, migrate_pages, move_pages | ENOSYS | as a kernel built without NUMA: NONOS knows no memory node (`overlay/src/nonos/memlock.c`); the GC of .NET reads it as a machine without NUMA |
| mprotect: execute gained, write on a page that runs, the RELRO span, the clock page, a surface or a device window | EACCES | MPRT refuses the whole range before any page changes (`src/syscall/microkernel/memory/protect_rule.rs`); no page holds code written at run time |
| mprotect of more than 2560 MiB in one call | EINVAL | MPRT takes at most what one MkMmap maps (`MAX_MMAP_SIZE`, [`src/syscall/microkernel/memory/consts.rs:23`](../../src/syscall/microkernel/memory/consts.rs#L23 "MAX_MMAP_SIZE")), the bound MkMunmap holds too, so one call judges and changes a bounded number of pages under the lock of the address space; Linux answers 0 over mappings that meet, or ENOMEM over a hole. PROT_SEM is taken and dropped, as Linux takes it |
| mmap with MAP_FIXED over a live range not covered by ranges of one MkMmap range the library kept: part mapped and part free, two separate mmaps, the program image or the first stack, a range past the 1024 the table holds | ENOMEM | NONOS has no call that replaces a mapping: MkMmap refuses a fixed range with any page mapped ([`src/syscall/microkernel/memory/consts.rs:23`](../../src/syscall/microkernel/memory/consts.rs#L23 "MAX_MMAP_SIZE")), so the library unmaps and maps again, and serves that only where the map again is sure to be taken. The pieces of one MkMmap range are all handed out by the allocator of the process or all outside its window, so MkMunmap gives them back and a fixed MkMmap takes them again ([`src/process/mmap_va/release.rs:53`](../../src/process/mmap_va/release.rs#L53 "release_part"), [`src/syscall/microkernel/memory/consts.rs:23`](../../src/syscall/microkernel/memory/consts.rs#L23 "MAX_MMAP_SIZE")). Ranges of two MkMmap calls may meet at the edge of that window, where the map again is refused (`reserve.rs:70`), and a range the library did not map it knows nothing of. Refused before anything is unmapped |
| mmap with MAP_FIXED_NOREPLACE over a live range | EEXIST | as Linux, kept ranges or not |
| mmap with write and execute together, MAP_FIXED over a live range included | EINVAL | MkMmap maps no page writable and executable; refused before anything is unmapped |
| mmap of a file shared, or with execute, MAP_FIXED or not | ENODEV | a private mapping, read or written, is a copy of the file taken at the call (`overlay/src/nonos/map_file.c`), which POSIX allows, and `/dev/zero` maps as anonymous memory; a shared one must see later writes to the file, which a copy would not, and a written page never runs |

## Known limits that are not the library to fix

- A file descriptor opened on one thread fails on another while vfs_pool
  keys handles by thread, as it does at 551bbd3470. Each request carries the
  calling the pid of the thread, so it works unchanged once
  vfs/handles-per-process (not yet merged) maps a
  thread to its process. Sockets do the same once
  net-sockets/sockets-per-process lands.
- `exit()` ends the threads the calling thread started at once; every other
  thread ends itself, and the threads it started, with the same code at its
  next slice of a wait in the library: a futex wait, a sleep, `wait4`, a
  `poll` or `select` with no socket among its descriptors
  (`overlay/src/nonos/sys.c`, `__nonos_end_if_exiting`). A thread that
  never waits there, one that spins or a `poll` on a socket with no time
  limit, goes on running: the kernel has no group exit yet.
- O_EXCL is a STAT before the create, not atomic against another process:
  the OPEN of vfs_pool has no exclusive bit.
- pread and pwrite are a seek, the transfer and a seek back, under a lock
  the library holds for that description: vfs_pool has no positioned READ
  or WRITE. Another process sharing the file is not held by that lock.
the LIST of - vfs_pool carries at most 64 KiB and leaves out what does not fit,
  with no continuation. A listing that comes back near that is asked again
  narrower, by its prefix and each next character, until every reply is
  whole (fd.c, load_listing): more calls for a large directory, but all of
  it. Names whose next character is outside ASCII are found only if a
  wider reply had them, and names over 255 bytes are never listed.
- A TCP read sees end of file only through POLL: RECV answers "nothing yet"
  after the FIN of the peer as before it. net.core (the standard image) serves
  POLL and reports the FIN; the legacy split stack does not serve it, and
  there a read at the end of a stream waits until SO_RCVTIMEO or O_NONBLOCK
  ends it. On net.core a reset sets POLL finished bit as a FIN does, so a
  reset connection reads as end of file, not ECONNRESET.
- Only nsh.front listens on the network. A listen by any other program is
  for this machine alone (capsule_net_sockets loopback/listen.rs): net.tcp
  is never asked, and only a connect to 127.0.0.0/8 reaches it, so no
  program takes connections from outside a mixnet while Direct is chosen.
- Loopback, 127.0.0.0/8, is net.sockets' own: a datagram goes to the socket
  bound to its port, and a stream connect pairs at once with the listener
  on its port, or is ECONNREFUSED when none holds it. Nothing reaches
  net.core or a wire, whatever network is chosen. Its queues are bounded,
  and so are the loopback listeners of each process (8) and streams (64).
- Sockets are IPv4 only (net.sockets takes family 4 alone): an AF_INET6
  socket is EAFNOSUPPORT. getaddrinfo still answers AAAA lookups.
- Of the terminal settings, ICANON, ECHO and the input mapping (ISTRIP,
  IGNCR, ICRNL, INLCR) take effect; the rest are kept and given back but
  change nothing. Ctrl+C ends the program while the Terminal edits lines and
  arrives as its byte once keys are raw, whatever ISIG says; a read waits
  for one byte whatever VMIN and VTIME say; the Terminal does its own output
  processing. A change of ICANON or ECHO with stdout not on the Terminal
  (`> f`) is EIO: the Terminal reads the switch from the output of the program.
- Each program keeps its own copy of the terminal settings, starting
  cooked and echoing. That is true when it starts: the Terminal sets both
  modes back when any foreground program ends, a crash included
  (capsule_terminal jobs/reap.rs). Nothing reads the modes back from the
  Terminal, so a child started on the same Terminal (posix_spawn with an
  inherited stdin, above) reports cooked and echoing under a parent that
  turned them off, and restoring its own settings undoes those of the parent.
  That needs the Terminal to answer for its modes.
- posix_spawn needs MkProcSpawn (std/process-spawn, merged to main after
  551bbd3470) and the ProcessSpawn right in the spawning program
  manifest. A child is a signed program in the store, its four files beside
  each other (`.elf`, `.nonos_id_cert.bin`, `.manifest.bin`,
  `.zk_trailer.bin`). The environment, working directory and arguments
  travel in a start blob of at most 4096 bytes: beyond that, posix_spawn
  fails with E2BIG. The streams of the child take the kernel stdio routes
  (proc-spawn/stdout-routes and stdin-routes, merged with it): a child that
  inherits this process stdout writes where this process does, as it
  writes; one that inherits stdin shares it, as a Unix child shares its
  those of parent; a pipe for stdout makes a child that gets ahead of its reader
  wait instead of losing output; /dev/null or a closed stdout goes nowhere.
  It has one output stream for stdout and stderr both: a separate pipe for
  stderr reads end of file, and stderr text arrives with stdout
  (proc-spawn/stderr-routes, not merged, would separate them). On a kernel
  without the routes the spawn is made without them, and this process
  copies or drops an inherited or /dev/null stdout only while it waits for
  the child, so such a child that writes a lot meanwhile loses output.
- The store forgets a file the moment its name is unlinked, closing every
  handle on it. A file this process has open is instead moved to a hidden
  name in its directory (`.nonos-unlinked.<pid>.<n>`), which listings leave
  out and the last close removes, so it stays readable and writable as
  POSIX keeps it. That holds within the process only: another program with
  the file open loses it at that last close. A process that ends with such
  a file open leaves it behind, and the next listing of that directory
  removes it once the process is gone. rmdir of a directory that holds
  nothing but such hidden names removes it, as Linux does once its files
  are unlinked: the move of this process up to the parent directory to wait
  out their last close, and a gone process are removed. A hidden name of
  another live process keeps the directory (ENOTEMPTY).
- rename replaces what the new name held in one RENAME, which the store
  makes as rename(2) does (vfs: rename as rename(2) does, merged to main
  after 551bbd3470), so no reader finds the name missing. Two replaces
  take two steps: a file this process has open is first moved to its
  hidden name, so it stays open, and a directory holding only such names
  is cleared first. A store older than that refuses a taken name (EEXIST),
  and the name is then taken away first in the same way. What is open
  under the old name, or under a renamed directory, follows it.
- /dev/tty is the Terminal the standard streams of the process are on, read
  as stdin and written as stdout; a process with none gets ENXIO. Other
  names under /dev, but /dev/null, are not devices.
- A read of a regular file returns all that was asked for unless the file
  ends first, in as many 64 KiB READs as it takes.
- UDP: the service puts the sender of each datagram (IPv4 and port) ahead of
  it; a read returns the payload alone, cut to the buffer as UDP cuts it
  (MSG_TRUNC gives the whole length), and recvfrom names the sender. A
  connected socket drops datagrams from anyone but its peer. The service
  sends only to where CONNECT points the socket, so sendto points it at
  its address for one datagram and back at the peer after, under the
  the lock of the socket; a socket with no peer keeps none (send is EDESTADDRREQ).
  sendmsg and recvmsg move one datagram whatever the iovecs.
- Advisory locks are kept by the process that takes them: the store keeps
  none and no service holds them across processes. Within a process they
  behave as on Linux (record locks never conflict with the process
  and go with any close of the file; OFD and flock locks conflict between
  descriptions and wait), so SQLite, which coordinates its connections in
  one process over the record locks, works. A lock held by another process
  is not seen: two programs writing one file must agree on it some other
  way.
- A pipe or socketpair lives in the process that made it. Nothing passes
  one to another program; a spawned child stdin and stdout are the
  kernel MkProcInput and MkProcOutput instead. A pipe holds 64 KiB, and
  F_SETPIPE_SZ sets it smaller (to a power of two pages, as Linux rounds,
  EBUSY below what it holds) or back up to 64 KiB; past that is EPERM, as
  Linux answers past pipe-max-size without CAP_SYS_RESOURCE.
- The listing of a directory descriptor is read at open. lseek to 0 (rewinddir)
  reads it afresh, so later changes show, as on Linux; lseek to a position
  getdents gave in d_off (seekdir) goes back there; any other is EINVAL.
- open with O_PATH keeps only O_DIRECTORY, O_NOFOLLOW and O_CLOEXEC, as Linux does, and
  is a read-only open of what the path names (`userland/nonos_musl/overlay/src/nonos/fd.c`, do_open): it serves fstat,
  fchdir and the *at calls, as the Zig std uses it for each directory it does not list;
  unlike Linux, a read or getdents on it is not refused.
- poll and select wait on pipes, socketpairs and files exactly, waking the
  moment another thread changes them. Where net.sockets serves WATCH and
  ARM (branch net-sockets-readiness-serve, not merged at
  551bbd3470), a poll that has to wait on sockets has the service ring its
  thread and sleeps in the inbox of the thread (MkIpcRecvFrom); a pipe
  change is sent there too (MkIpcSendToPid), and until such a send has been
  seen to work, as a capsule held to a peer list is refused it, the wait
  also looks again every 5 ms (`POLL_SLICE_MS`). The contents of the doorbell are never trusted: it prompts ARM(0), whose reply comes from the
  service and also hands back what a doorbell lost to a call carried. The
  service rings one thread per socket, so a second thread polling the same
  socket at once looks again on the slice. The console, the output of a child,
  and every socket under a service with no WATCH (asked once per process)
  announce nothing, and a poll watching them looks again every 5 ms. To
  see that input has come, a
  check takes it: the bytes of stdin, a datagram, a connection waiting on a
  listener. The library keeps it for the next read or accept, so nothing is
  lost.
- Socket options net.sockets has no counterpart for (TCP_NODELAY,
  SO_KEEPALIVE, SO_RCVBUF, SO_SNDBUF, IP_TOS, IP_TTL and the rest of
  `recorded_opts` in sock.c) are checked, kept and given back by
  getsockopt, and change nothing on the wire.
- A watchdog thread cannot end the process it is in when its main thread
  spins (no group exit, above), so a test runner cannot stop a test hung there; libc-test
  runner puts tests that start threads on a worker it can end instead
  (`test/runner.c`).

## Tests

`test/fake/run.sh` builds fd.c, statx.c, sock.c, pipe.c, unix.c, poll.c, the epoll, eventfd,
hint, memory lock and sysinfo files, pthread_getattr_np.c and crt1.c on the host under AddressSanitizer and
UndefinedBehaviorSanitizer against fake vfs_pool and net.sockets services that can be made
to lie, runs every test, and then takes each fix back out (`test/fake/reverts.py`) to show
its test fails without it.
Its last stage (`test/fake/run_tsan.sh`) runs the threaded tests under
ThreadSanitizer, those of futex_waitv among them, and takes each race fix
back out to show the race is reported.

Under ThreadSanitizer, run.sh tries each race revert up to TSAN_TRIES
times (40 in the gate). The revert `flags-atomic` shows its race in
about 6 to 8 of 40 single runs, so on a host under heavy load one run
of 40 tries can miss it and report `NOT CAUGHT flags-atomic`; a second
run catches it. Any other NOT CAUGHT line is a real failure.

`test/check-fetch.sh` holds `fetch.sh` to its order and its refusal
against hosts made as file: URLs, with no network.

`test/build-libc-test.sh` links libc-test and the tests of NONOS itself (`test/nonos`, first) into one
program, the `libc-test` tool capsule (`userland/capsule_libc_test`); `test/libc-test.steps` runs it on a
development image with `tools/nonos-drive`, and `test/main-stack.steps` runs the two stack tests alone.
