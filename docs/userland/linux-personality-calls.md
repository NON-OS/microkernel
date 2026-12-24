# The Linux personality: served and refused calls

Which Linux system calls the personality answers, which it refuses on purpose, and why; part of [The Linux personality](linux-personality.md).

## Which calls are served

The personality answers 256 of the 373 x86_64 Linux system calls, 68.6%. The count comes from this tool, which only reads the source:

```sh
python3 tools/nonos-linux-coverage --list
```

It prints `[syscalls] 256 of 373 served (68.6%)` on this tree, then the count refused on purpose and the count unserved. The denominator is `userland/capsule_linux/abi/x86_64-syscalls.txt`. The flake check `static-abi` runs the same tool with `--baseline` and fails when fewer than 256 calls are served, the number in `scripts/baselines/linux-syscalls.txt`, and passes `--needed userland/capsule_linux/abi/toolchain-calls.txt` too ([`tools/nix/checks.nix:453`](../../tools/nix/checks.nix#L453 "nonos-linux-coverage"), `static-abi`).

The calls are routed in two stages. Process, futex, sleep and blocking calls go first, because they can leave the caller parked ([`userland/capsule_linux/src/linux/serve/dispatch.rs:40-80`](../../userland/capsule_linux/src/linux/serve/dispatch.rs#L40-L80 "route"), `route`). The rest go through the file, link, network, memory, process and signal tables and a short list of single calls ([`userland/capsule_linux/src/linux/serve/table/all.rs:30-76`](../../userland/capsule_linux/src/linux/serve/table/all.rs#L30-L76 "plain"), `plain`). Served, by family:

- Files and paths: `open`, `openat`, `openat2`, `read`, `write`, the vector and positional forms, `stat` and `statx`, `getdents64`, `rename` and `renameat2`, `link` and `symlink`, the `*xattr` calls, `copy_file_range`, `sendfile`, `fsync`, `flock`.
- Memory: `mmap`, `munmap`, `mprotect`, `mremap`, `brk`, `madvise`, `memfd_create`, the `mlock` family, the NUMA calls on the one node a guest sees, among them `migrate_pages`, which moves no page, `move_pages`, which answers node 0 for each backed page, and `set_mempolicy_home_node`, which takes node 0 alone, and the protection key calls, which give out no key: `pkey_alloc` answers `ENOSPC` and `pkey_mprotect` with key -1 is `mprotect`.
- Processes and threads: `clone`, `fork`, `vfork`, `execve`, `wait4`, `waitid`, `exit`, `exit_group`, `futex`, `futex_waitv`, which parks one thread on up to 128 words and counts each word as a waiter, and the futex2 forms `futex_wake`, `futex_wait` and `futex_requeue` (32-bit words only, as on Linux), `set_tid_address`, `arch_prctl`, `prctl`, the uid, gid and session calls, `prlimit64`.
- Signals and time: `rt_sigaction`, `rt_sigprocmask`, `rt_sigreturn`, `rt_sigsuspend`, `rt_sigtimedwait`, `sigaltstack`, `kill`, `tgkill`, `signalfd4`, POSIX timers, interval timers, `clock_gettime`, `nanosleep`, `clock_nanosleep`, and `adjtimex` and `clock_adjtime`, which read the state of a clock nothing disciplines and refuse every change with `EPERM`.
- Events: `poll`, `ppoll`, `select`, `pselect6`, the `epoll` calls, `eventfd2`, `timerfd_*`, pipes.
- Sockets: `socket`, `socketpair`, `connect`, `bind`, `listen`, `accept4`, the send and receive calls, socket options.

Two answers are deliberate non-answers. `clone3` returns `ENOSYS` so that glibc falls back to `clone`, which is served ([`userland/capsule_linux/src/linux/call/glibc_sched.rs:68-72`](../../userland/capsule_linux/src/linux/call/glibc_sched.rs#L68-L72 "clone"), `clone3`). `rseq` and `set_robust_list` succeed and do nothing ([`userland/capsule_linux/src/linux/serve/table/all.rs:63`](../../userland/capsule_linux/src/linux/serve/table/all.rs#L63 "SET_ROBUST_LIST"), `plain`).

A number that nothing serves returns `ENOSYS`, 38, and puts `[LINUX] unserved` on the log with the number of the call, as `nr=275` for `splice`, so a program that dies on a missing call leaves the number it needed ([`userland/capsule_linux/src/linux/serve/unserved.rs:41-58`](../../userland/capsule_linux/src/linux/serve/unserved.rs#L41-L58 "ENOSYS"), `unserved`). The name table of the personality holds only calls it serves, so an unserved one is named by number ([`userland/capsule_linux/src/linux/serve/unserved.rs:45-50`](../../userland/capsule_linux/src/linux/serve/unserved.rs#L45-L50 "decimal"), `decimal`); `tools/nonos-linux-coverage --list` gives the names.

## What is refused, and why

One hundred and seventeen calls are refused on purpose. Each one logs `[LINUX] refused` with its reason ([`userland/capsule_linux/src/linux/serve/refused.rs:22-30`](../../userland/capsule_linux/src/linux/serve/refused.rs#L22-L30 "refused"), `refused`). The calls and their reasons are in three tables: the ones the isolation model of NONOS decides and the ones Linux keeps for a privileged caller ([`userland/capsule_linux/src/linux/serve/refused_own.rs:30-106`](../../userland/capsule_linux/src/linux/serve/refused_own.rs#L30-L106 "REFUSED"), `REFUSED`), the ones Linux itself answers `ENOSYS` on x86_64 ([`userland/capsule_linux/src/linux/serve/refused_gone.rs:23-43`](../../userland/capsule_linux/src/linux/serve/refused_gone.rs#L23-L43 "GONE"), `GONE`), and the ones of a feature this kernel is built without or that Linux added after 6.1, the release `uname` names ([`userland/capsule_linux/src/linux/serve/refused_absent.rs:24-56`](../../userland/capsule_linux/src/linux/serve/refused_absent.rs#L24-L56 "ABSENT"), `ABSENT`).

| Calls | Errno | Reason |
|---|---|---|
| `ptrace` | `EPERM` | a guest does not inspect or steer another |
| `process_vm_readv`, `process_vm_writev` | `EPERM` | no guest reads or writes the memory of another |
| `process_mrelease` | `EPERM` | no guest reaps the memory of another |
| `capget`, `capset` | `EPERM` | capabilities are the kernel, not Linux |
| `mount`, `umount2` | `EPERM` | the tree is laid out by the personality |
| `chroot` | `EPERM` | the family is already rooted |
| `unshare`, `setns` | `EPERM` | namespaces are the personality |
| `io_uring_setup`, `io_uring_enter`, `io_uring_register` | `ENOSYS` | a second call path around the gate |
| `inotify_init`, `inotify_init1`, `inotify_add_watch`, `inotify_rm_watch` | `ENOSYS` | the store sends no change events to watch |
| `io_setup`, `io_destroy`, `io_getevents`, `io_submit`, `io_cancel`, `io_pgetevents` | `ENOSYS` | a second call path around the gate |
| `add_key`, `request_key`, `keyctl` | `ENOSYS` | the keys of this machine are the keyring capsule |
| `landlock_create_ruleset`, `landlock_add_rule`, `landlock_restrict_self` | `ENOSYS` | the box confines the family |
| `modify_ldt` | `ENOSYS` | no guest edits the segment tables |
| `perf_event_open` | `ENOSYS` | no guest counts what the processor does |
| `fanotify_init`, `fanotify_mark` | `ENOSYS` | the store sends no change events to watch |
| `name_to_handle_at`, `open_by_handle_at` | `ENOSYS` | the store hands out no file handles |
| `map_shadow_stack` | `ENOSYS` | no guest is given a shadow stack |
| `splice`, `tee`, `vmsplice` | `ENOSYS` | a pipe copies and lends no pages; a guest reads and writes, as Go and Rust std do when `splice` answers `ENOSYS` |
| `remap_file_pages` | `ENOSYS` | deprecated by Linux, which only emulates it; a guest maps the file again with `mmap` |
| `syslog` | `EPERM` | no guest reads or clears the kernel log |
| `vhangup` | `EPERM` | the personality keeps the terminals |
| `pivot_root` | `EPERM` | the tree is laid out by the personality |
| `acct` | `EPERM` | no guest keeps process accounting |
| `settimeofday`, `clock_settime` | `EPERM` | the clock is set by the kernel alone |
| `swapon`, `swapoff` | `EPERM` | the kernel alone pages memory |
| `reboot` | `EPERM` | only the person restarts the machine |
| `sethostname`, `setdomainname` | `EPERM` | the machine names itself |
| `iopl`, `ioperm` | `EPERM` | no guest reaches I/O ports |
| `init_module`, `finit_module`, `delete_module` | `EPERM` | no guest loads code into the kernel |
| `quotactl` | `EPERM` | the store keeps its own budget |
| `kexec_load`, `kexec_file_load` | `EPERM` | no guest replaces the kernel |
| `move_mount`, `fsopen`, `fsmount`, `fspick` | `EPERM` | the tree is laid out by the personality |
| `bpf` | `EPERM` | no guest loads code into the kernel |
| `userfaultfd` | `EPERM` | no guest serves the page faults of memory |
| `uselib`, `ustat`, `sysfs`, `_sysctl`, `create_module`, `get_kernel_syms`, `query_module`, `nfsservctl`, `lookup_dcookie` | `ENOSYS` | removed from Linux, which answers `ENOSYS` too |
| `getpmsg`, `putpmsg`, `afs_syscall`, `tuxcall`, `security`, `epoll_ctl_old`, `epoll_wait_old`, `vserver` | `ENOSYS` | numbers Linux reserves and never served |
| `open_tree`, `fsconfig`, `mount_setattr` | `EPERM` | the tree is laid out by the personality |
| `quotactl_fd` | `EPERM` | the store keeps its own budget |
| `pidfd_getfd` | `EPERM` | no guest takes the descriptors of another |
| `set_thread_area`, `get_thread_area` | `ENOSYS` | served by Linux to 32-bit programs alone |
| `shmget`, `shmat`, `shmctl`, `shmdt` | `ENOSYS` | no System V shared memory; a guest shares memory by `mmap` |
| `semget`, `semop`, `semctl`, `semtimedop` | `ENOSYS` | no System V semaphores; a guest waits on a futex |
| `msgget`, `msgsnd`, `msgrcv`, `msgctl` | `ENOSYS` | no System V message queues; a guest uses a pipe or a socket |
| `mq_open`, `mq_unlink`, `mq_timedsend`, `mq_timedreceive`, `mq_notify`, `mq_getsetattr` | `ENOSYS` | no POSIX message queues; a guest uses a socket |
| `kcmp` | `ENOSYS` | no guest compares the kernel objects of two processes |
| `seccomp` | `ENOSYS` | the box confines the family, and `prctl` has no seccomp mode |
| `memfd_secret` | `ENOSYS` | no memory is hidden from the kernel that maps it |
| `cachestat` | `ENOSYS` | added in Linux 6.5, after the 6.1 `uname` names |
| `statmount`, `listmount`, `lsm_get_self_attr`, `lsm_set_self_attr`, `lsm_list_modules` | `ENOSYS` | added in Linux 6.8, after the 6.1 `uname` names |

That is forty-one `EPERM` refusals and seventy-six `ENOSYS` ones. The privileged ones answer what Linux answers a program without the capability, and the removed ones what Linux itself answers. Four of the privileged ones are refused whole where Linux reads the arguments first: `open_tree`, `fsconfig`, `quotactl_fd` and `pidfd_getfd` answer `EPERM` to every call, while Linux answers `EBADF` for a descriptor that is not open, serves an `open_tree` that copies no tree as a plain open, and lets a program read its own quota. No guest holds a mount context, a quota or the right to the descriptors of another process, so these stay closed. The ones of a feature left out, System V IPC, POSIX message queues, `kcmp`, `seccomp` and `memfd_secret`, answer what a Linux built without that feature answers, and the ones Linux added after 6.1 what that release answers. `tools/nonos-linux-coverage` counts them apart from the served calls and fails when a refusal names a call that is also served, names a number by another name, or answers anything but `EPERM` or `ENOSYS`. Of the 373 calls, 256 are served and 117 are refused on purpose; none is left unserved.
