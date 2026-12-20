# The Linux personality

NONOS runs unmodified x86_64 Linux programs through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), a [capsule](../overview/glossary-boot-root-record.md#capsule) that answers each Linux system call the kernel hands it, while the program itself holds no capability at all.

How a person runs these programs from the Terminal is on [Linux programs](../using/linux-programs.md). This page is the view of the developer.

## How a Linux program runs

The kernel serves no Linux system call itself. The personality, `capsule_linux`, is the only capsule that holds ForeignExec, the right to create a process the kernel has not verified, build its address space and answer its calls ([`userland/capsule_linux/Capsule.mk:4-9`](../../userland/capsule_linux/Capsule.mk#L4-L9 "ForeignExec"), `ForeignExec`). No other entry in `tools/nix/capsules.json` declares that bit.

```mermaid
sequenceDiagram
  participant G as guest
  participant K as kernel
  participant L as capsule_linux
  L->>K: mk_foreign_spawn
  G->>K: Linux syscall
  K->>L: ForeignFrame
  L->>K: mk_foreign_reply
  K-->>G: return value
```

1. The personality calls `mk_foreign_spawn`, which makes an empty process with a kernel stack and a [capability word](../overview/glossary-boot-root-record.md#capability-word) of 0 ([`src/process/caps/calls.rs:100-125`](../../src/process/caps/calls.rs#L100-L125 "install_spawn"), `install_spawn`). This [guest](../overview/glossary-dma-pool.md#guest) is supervised by the capsule that made it. One supervisor holds at most 1024 guests and threads; past that the call is `EAGAIN` ([`src/process/foreign/room.rs:33-38`](../../src/process/foreign/room.rs#L33-L38 "MAX_GUESTS"), `MAX_GUESTS`).
2. The personality loads the ELF into the guest and starts it. Before that, a program read from the [file store](../overview/glossary-dma-pool.md#file-store) must prove itself; see [What it runs](#what-it-runs).
3. When the guest executes `syscall`, the kernel does not recognise the number, parks the guest and wakes its supervisor ([`src/process/foreign/trap.rs:26-57`](../../src/process/foreign/trap.rs#L26-L57 "syscall"), `redirect`).
4. The personality waits for such a trap with `mk_foreign_wait`, at most 250 ms at a time and less when a sleeper, a closing stream or a frame is due sooner, answers it, and between traps settles sleepers, futexes and waits and reaps what has exited ([`userland/capsule_linux/src/linux/serve/loop_impl.rs:20-42`](../../userland/capsule_linux/src/linux/serve/loop_impl.rs#L20-L42 "mk_foreign_wait"), `WAIT_MS`).
5. The answer goes back with `mk_foreign_reply` and the guest resumes with that value in `rax`. A call that has to block, such as a read on an empty pipe or `futex` wait, is parked inside the personality and answered later.

Guest memory is read and written through the kernel, by pid, with `mk_peer_read` and `mk_peer_write` ([`userland/capsule_linux/src/linux/guest/mem_copy.rs:22`](../../userland/capsule_linux/src/linux/guest/mem_copy.rs#L22 "mk_peer_write"), `mk_peer_read`). Each of these calls is gated on ForeignExec; `MkForeignSpawn`, for example, is `MFSP` ([`abi/syscalls.toml:631-634`](../../abi/syscalls.toml#L631-L634 "args"), `MFSP`).

## Which calls are served

The personality answers 256 of the 373 x86_64 Linux system calls, 68.6%. The count comes from this tool, which only reads the source:

```sh
python3 tools/nonos-linux-coverage --list
```

It prints `[syscalls] 256 of 373 served (68.6%)` on this tree, then the count refused on purpose and the count unserved. The denominator is `userland/capsule_linux/abi/x86_64-syscalls.txt`. The flake check `static-abi` runs the same tool with `--baseline` and fails when fewer than 256 calls are served, the number in `scripts/baselines/linux-syscalls.txt` ([`tools/nix/checks.nix:253`](../../tools/nix/checks.nix#L253 "standIns"), `baseline`).

The calls are routed in two stages. Process, futex, sleep and blocking calls go first, because they can leave the caller parked ([`userland/capsule_linux/src/linux/serve/dispatch.rs:40-80`](../../userland/capsule_linux/src/linux/serve/dispatch.rs#L40-L80 "route"), `route`). The rest go through the file, link, network, memory, process and signal tables and a short list of single calls ([`userland/capsule_linux/src/linux/serve/table/all.rs:30-76`](../../userland/capsule_linux/src/linux/serve/table/all.rs#L30-L76 "plain"), `plain`). Served, by family:

- Files and paths: `open`, `openat`, `openat2`, `read`, `write`, the vector and positional forms, `stat` and `statx`, `getdents64`, `rename` and `renameat2`, `link` and `symlink`, the `*xattr` calls, `copy_file_range`, `sendfile`, `fsync`, `flock`.
- Memory: `mmap`, `munmap`, `mprotect`, `mremap`, `brk`, `madvise`, `memfd_create`, the `mlock` family, the NUMA calls on the one node a guest sees, among them `migrate_pages`, which moves no page, `move_pages`, which answers node 0 for each backed page, and `set_mempolicy_home_node`, which takes node 0 alone, and the protection key calls, which give out no key: `pkey_alloc` answers `ENOSPC` and `pkey_mprotect` with key -1 is `mprotect`.
- Processes and threads: `clone`, `fork`, `vfork`, `execve`, `wait4`, `waitid`, `exit`, `exit_group`, `futex`, `futex_waitv`, which parks one thread on up to 128 words and counts each word as a waiter, and the futex2 forms `futex_wake`, `futex_wait` and `futex_requeue` (32-bit words only, as on Linux), `set_tid_address`, `arch_prctl`, `prctl`, the uid, gid and session calls, `prlimit64`.
- Signals and time: `rt_sigaction`, `rt_sigprocmask`, `rt_sigreturn`, `rt_sigsuspend`, `rt_sigtimedwait`, `sigaltstack`, `kill`, `tgkill`, `signalfd4`, POSIX timers, interval timers, `clock_gettime`, `nanosleep`, `clock_nanosleep`, and `adjtimex` and `clock_adjtime`, which read the state of a clock nothing disciplines and refuse every change with `EPERM`.
- Events: `poll`, `ppoll`, `select`, `pselect6`, the `epoll` calls, `eventfd2`, `timerfd_*`, pipes.
- Sockets: `socket`, `socketpair`, `connect`, `bind`, `listen`, `accept4`, the send and receive calls, socket options.

Two answers are deliberate non-answers. `clone3` returns `ENOSYS` so that glibc falls back to `clone`, which is served ([`userland/capsule_linux/src/linux/call/glibc_sched.rs:68-72`](../../userland/capsule_linux/src/linux/call/glibc_sched.rs#L68-L72 "clone"), `clone3`). `rseq` and `set_robust_list` succeed and do nothing ([`userland/capsule_linux/src/linux/abi/nr_high.rs:52`](../../userland/capsule_linux/src/linux/abi/nr_high.rs#L52 "SET_ROBUST_LIST"), `SET_ROBUST_LIST`).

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

## What it runs

When the file store has no file at a path and the name is `busybox` or one of its programs, bare or in `/bin`, `/sbin`, `/usr/bin` or `/usr/sbin`, the personality runs its built-in BusyBox 1.36.1, compiled static against musl and embedded in the capsule; a file the store does hold always runs instead ([`userland/capsule_linux/src/linux/built_in.rs:25-44`](../../userland/capsule_linux/src/linux/built_in.rs#L25-L44 "busybox"), `BUILT_IN`). The binary is built by `tools/nonos-busybox-build` from the upstream release at a pinned SHA-256 and the committed `userland/capsule_linux/guests/busybox.config` (`tools/nonos-busybox-build:39-41`, `SHA256`). The flake check `busybox-source` compares the committed binary with one built from source (`tools/nix/checks.nix:287-292`, `busybox`); it did not pass on this commit, so this release does not claim that the two match.

Nineteen more programs are built from pinned upstream sources and signed and enrolled like capsules, each with target `x86_64-unknown-linux-musl` and a required capability word of 0 ([`userland/linux_userland/Userland.mk:107-124`](../../userland/linux_userland/Userland.mk#L107-L124 "LINUX_USERLAND_CAPSULE"), `LINUX_USERLAND_CAPSULE`):

| Program | Path in the Linux tree |
|---|---|
| CPython | `/usr/bin/python3`, with its standard library as `/usr/lib/python312.zip` |
| Lua, Perl, Tcl, mruby, QuickJS | `/usr/bin/lua`, `/usr/bin/perl`, `/usr/bin/tclsh`, `/usr/bin/mruby`, `/usr/bin/qjs` |
| SQLite shell | `/usr/bin/sqlite3` |
| jq, gojq | `/usr/bin/jq`, `/usr/bin/gojq` |
| ripgrep, fd | `/usr/bin/rg`, `/usr/bin/fd` |
| zstd, nano, make, OpenSSL | `/usr/bin/zstd`, `/usr/bin/nano`, `/usr/bin/make`, `/usr/bin/openssl` |
| John the Ripper | `/usr/bin/john`, with its config and word list in `/usr/share/john/` |
| the Qwen chat program | `/bin/qwenchat`, plus builds for x86-64-v2 and baseline x86-64 |

The list is [`userland/linux_userland/Userland.mk:153-181`](../../userland/linux_userland/Userland.mk#L153-L181 "LINUX_USERLAND_GUEST") (`LINUX_USERLAND_GUEST`). Every one of them is carried in the image [package store](../overview/glossary-linux-personality.md#package-store); the separate package list in `tools/nix/store.json` is empty in this release. Python finds a CA bundle at `/etc/ssl/cert.pem`, so its `ssl` module can verify a TLS peer ([`userland/linux_userland/Userland.mk:190-200`](../../userland/linux_userland/Userland.mk#L190-L200 "LINUX_USERLAND_STORE_ENTRIES"), `LINUX_USERLAND_STORE_ENTRIES`). Every guest runs as uid 0: `getuid`, `geteuid`, `getgid` and `getegid` all answer 0 ([`userland/capsule_linux/src/linux/abi/nr_high.rs:20`](../../userland/capsule_linux/src/linux/abi/nr_high.rs#L20 "GETUID"), `GETUID`), and the shipped `/etc/passwd` gives uid 0 the home `/root` ([`userland/linux_userland/Userland.mk:208-213`](../../userland/linux_userland/Userland.mk#L208-L213 "LINUX_USERLAND_STORE_ENTRIES"), `LINUX_USERLAND_STORE_DEPS`). How the Qwen model tiers are chosen and installed is on [Local AI](../using/local-ai.md).

A program from the file store runs only after it proves itself; the built-in BusyBox is already covered by the [manifest](../overview/glossary-linux-personality.md#manifest) of the personality. The proof is checked after the guest family exists and before the guest first instruction, so the kernel seal records the measurement of the program ([`userland/capsule_linux/src/linux/start_guest/prove.rs:29-38`](../../userland/capsule_linux/src/linux/start_guest/prove.rs#L29-L38 "prove"), `prove`). The same proof is asked of the interpreter of the program (`image/interp_ld.rs:37`), of each file it maps executable (`call/mem/map_exec.rs:46`) and of each program it `execve`s (`call/spawn/exec_resolve.rs:54`). A proof the kernel accepted is answered again within the same family without hashing the bytes again, and only for those exact bytes ([`userland/capsule_linux/src/linux/attest.rs:30-45`](../../userland/capsule_linux/src/linux/attest.rs#L30-L45 "attest_seen"), `attest_seen`). The proof, an [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer), sits beside the program as `.zk_trailer.bin`. With a certificate and a manifest there too, it is checked by `mk_capsule_verify`, the exact chain the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) runs ([`userland/capsule_linux/src/linux/attest_publisher.rs:19-47`](../../userland/capsule_linux/src/linux/attest_publisher.rs#L19-L47 "mk_capsule_verify"), `mk_capsule_verify`). With a trailer alone, it must be one this machine made for a program holding no capabilities ([`userland/capsule_linux/src/linux/attest_local.rs:24-39`](../../userland/capsule_linux/src/linux/attest_local.rs#L24-L39 "GUEST_CAPS"), `GUEST_CAPS`). A refused program does not run, and the Terminal says so.

The install role also installs Alpine, Debian and pacman packages. A name with `deb:` or `pacman:` in front picks the family, and each family keeps its own tree, so a Debian `jq` never lands on the Alpine one ([`userland/capsule_linux/src/linux/file/family.rs:35-51`](../../userland/capsule_linux/src/linux/file/family.rs#L35-L51 "PLACES"), `PLACES`).

## The filesystem a guest sees

- The guest `/` is the tree of the family in the file store: `/linux` for Alpine and the shipped programs, `/linux-deb` and `/linux-pacman` for the others. No path a guest is given back names that root ([`userland/capsule_linux/src/linux/file/root.rs:36-68`](../../userland/capsule_linux/src/linux/file/root.rs#L36-L68 "under_root"), `under_root`).
- The shared tree is written by installs only. A guest that writes there gets a read-only file system error ([`userland/capsule_linux/src/linux/file/root.rs:36-42`](../../userland/capsule_linux/src/linux/file/root.rs#L36-L42 "under_root"), `writable`).
- `/tmp`, `/dev/shm`, `/home`, `/root`, `/run` and `/var/tmp` are private to the family: they live under `/linux-private/` and a random id, outside the tree of every family, and are cleared at the end ([`userland/capsule_linux/src/linux/file/private/names.rs:28-67`](../../userland/capsule_linux/src/linux/file/private/names.rs#L28-L67 "PRIVATE"), `PRIVATE`).
- Those private directories hold at most 16 MiB and 1536 names together, `ENOSPC` past either, because they live in the file store every capsule shares ([`userland/capsule_linux/src/linux/file/system/declared/sizes.rs:62-75`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L62-L75 "ENOSPC"), `PRIVATE_NAMES`). The names are enough for the GTK mime database, built there before a GTK program starts: 1068 names while it is built, fifteen kept after ([`userland/capsule_linux/src/linux/gtk_prep/mime.rs:35-63`](../../userland/capsule_linux/src/linux/gtk_prep/mime.rs#L35-L63 "AFTER"), `AFTER`).
- A guest is told it has one CPU, a pid maximum of 32768, 100 clock ticks a second and 64 KiB pipes ([`userland/capsule_linux/src/linux/file/system/declared/sizes.rs:44-62`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L44-L62 "PIPE_MAX"), `PIPE_MAX`). One CPU is only what the personality reports to its guests, while the kernel itself schedules on every core and runs a guest threads, each a kernel process, on any of them. A shipped Qwen tier is the exception: it is told how many CPUs are online, so its threads fit the machine (`cpus` in [`userland/capsule_linux/src/linux/file/system/declared/sizes.rs:44-58`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L44-L58 "PIPE_MAX")).

## Networking

No role that runs a guest holds Network (`src/userspace/capsule_linux/roles.rs`). The kernel lets a ForeignExec holder without Network reach two network services only, `net.anon` and `net.socks5` (`src/services/registry/policy.rs`, `admits_foreign`), and each serves a run streams only once it has granted that run the anonymity network: by the policy of the program, when it grants `NET_ANON`, the kernel verified the policy and proved the program in the family of the run; or by the box of the run, read from its command line as the kernel set it, which then reaches only the destinations the box names (`userland/linux_net_grant`, `userland/capsule_linux/design/network-grant.md`). The personality asks for the grant at the first stream of the run (`userland/capsule_linux/src/linux/net/grant/ask.rs`). Traffic goes over the anonymity network the person chose, Nym or Tor, never Direct ([Run a program in a box](../using/linux-box.md)). The install role holds Network, and it is spawned only to install or remove a package.

The rules the personality applies before that point:

- A guest binds and listens only on 127.0.0.0/8, which reaches nothing outside its family; anything else is `EACCES`. A datagram to outside the family is `ENETUNREACH`. A raw internet socket is `EPERM`, and any family but `AF_INET` and `AF_UNIX` is `EAFNOSUPPORT` ([`userland/capsule_linux/src/linux/net/policy.rs:22-63`](../../userland/capsule_linux/src/linux/net/policy.rs#L22-L63 "EAFNOSUPPORT"), `not_loopback`; [`userland/capsule_linux/src/linux/net/socket.rs:46-49`](../../userland/capsule_linux/src/linux/net/socket.rs#L46-L49 "EAFNOSUPPORT"), `EAFNOSUPPORT`).
- There is no IPv6, loopback included: `socket(AF_INET6, ...)` is `EAFNOSUPPORT`, which is what Linux answers when booted with IPv6 disabled, so a program falls back to IPv4 as it does there. The Go stack probe then reports no IPv6, and a `tcp` listen or dial takes `AF_INET`. `net/http/httptest` asks for `[::1]:0` only after `127.0.0.1:0` failed and reports that second error, so `listen tcp6 [::1]:0: socket: address family not supported by protocol` from it means the IPv4 listen failed first. `[::1]` is not served because neither the sockets of this personality nor `net.sockets` hold an IPv6 address; the native Go port (`userland/nonos_go`) answers `tcp6` the same way. A loopback listen also needs `NET_LISTEN_LO`, or the address `SERVE_ONE` names, in the policy of the program, and is `EACCES` without it ([`userland/capsule_linux/src/linux/net/serve_one/gate.rs:40-50`](../../userland/capsule_linux/src/linux/net/serve_one/gate.rs#L40-L50 "EACCES"), `gate`).
- A stream to outside the family is sent by the system default network. [Tor](../overview/glossary-stark-proof.md#tor-network) goes to `net.anon`; [Nym](../overview/glossary-linux-personality.md#nym-mixnet) goes to `net.socks5`, naming the host unresolved; Direct also goes to `net.socks5`, because a guest is never given a direct socket. A default that cannot be read, or a chosen network that is not running, is waited for until the time of the open is up and is then `ENETUNREACH`; nothing else is tried ([`userland/capsule_linux/src/linux/net/guest_route.rs:63-75`](../../userland/capsule_linux/src/linux/net/guest_route.rs#L63-L75 "path"), `path`).
- A family that holds a model gets no internet socket at all, `EACCES`, and a model is not opened while an internet socket is ([`userland/capsule_linux/src/linux/net/offline.rs:43-51`](../../userland/capsule_linux/src/linux/net/offline.rs#L43-L51 "EACCES"), `refuse_inet`).

The network choices themselves are explained on [Privacy networks](../using/privacy-network.md).

## Processes, threads and signals

- Every process and thread of a guest is a kernel process. A family holds at most 512 tasks, zombies included, and a `fork` or `clone` past that is `EAGAIN`; `getrlimit` reports the same limit ([`userland/capsule_linux/src/linux/call/spawn/tasks.rs:25-41`](../../userland/capsule_linux/src/linux/call/spawn/tasks.rs#L25-L41 "EAGAIN"), `MAX_TASKS`).
- A thread exiting is not the process exiting: `exit` from a thread ends the thread, and `exit_group` ends the process ([`userland/capsule_linux/src/linux/serve/dispatch.rs:48-54`](../../userland/capsule_linux/src/linux/serve/dispatch.rs#L48-L54 "exit_thread"), `exit_thread`).
- The thread pointer is set per thread through the kernel, and `getrandom` returns at most 256 bytes a call from the kernel random source ([`userland/capsule_linux/src/linux/call/thread.rs:47-60`](../../userland/capsule_linux/src/linux/call/thread.rs#L47-L60 "getrandom"), `getrandom`).
- Signals are kept and delivered by the personality: actions, masks, alternate stacks, `signalfd`, queued real-time signals, POSIX and interval timers. A caught signal enters its handler through the Linux `rt_sigframe` when the thread returns from a call, when the signal ends a wait it is parked in, or when the kernel stops it running; an uncaught one does what its default says, and a default of ending the process ends all of it ([`userland/capsule_linux/src/linux/serve/deliver.rs:18-23`](../../userland/capsule_linux/src/linux/serve/deliver.rs#L18-L23 "rt_sigframe"), `rt_sigframe`).

## Pseudo-terminals

A guest can make a pseudo-terminal, as a terminal emulator such as `foot` does before it starts its shell. Opening `/dev/ptmx` makes a pair at the lowest free number and gives its master, at most 64 pairs a family. `TIOCGPTN` gives the number, `TIOCSPTLCK` clears its lock, and `/dev/pts/N` then opens the slave; while it is locked the open is `EIO` ([`userland/capsule_linux/src/linux/pty/open.rs:31`](../../userland/capsule_linux/src/linux/pty/open.rs#L31 "open"), `open`; [`userland/capsule_linux/src/linux/pty/lookup.rs:29`](../../userland/capsule_linux/src/linux/pty/lookup.rs#L29 "may_open"), `may_open`). A session leader that opens the slave without `O_NOCTTY`, or asks with `TIOCSCTTY`, takes it as its controlling terminal, and `/dev/tty` then opens it ([`userland/capsule_linux/src/linux/pty/ioctl_ctty.rs:42`](../../userland/capsule_linux/src/linux/pty/ioctl_ctty.rs#L42 "ctty"), `ctty`).

What the master writes passes the line discipline of the slave: input mapping, `^C`, `^\` and `^Z` as signals for the foreground group under `ISIG`, line editing and end of file under `ICANON`, and echo ([`userland/capsule_linux/src/linux/pty/disc.rs:46`](../../userland/capsule_linux/src/linux/pty/disc.rs#L46 "receive"), `receive`). What the slave writes passes output processing, so a newline reaches the master as CR LF under `ONLCR`. Both sides read and set the one set of settings and window size, and a changed size is `SIGWINCH` for the foreground group ([`userland/capsule_linux/src/linux/pty/table_io.rs:37`](../../userland/capsule_linux/src/linux/pty/table_io.rs#L37 "resize"), `resize`). A reader or writer that would wait is parked as on a pipe. Before each answer the personality notes which sides are still open anywhere in the family. When the master has gone, the slave reads end of file and its session leader gets `SIGHUP`. When every slave has gone, the master reads `EIO` and polls as hung up ([`userland/capsule_linux/src/linux/pty/note.rs:30`](../../userland/capsule_linux/src/linux/pty/note.rs#L30 "note"), `note`; [`userland/capsule_linux/src/linux/pty/side.rs:31`](../../userland/capsule_linux/src/linux/pty/side.rs#L31 "master_read"), `master_read`).

## Tests

`capsule_linux_proofs` mounts the pure modules of the personality on the host, among them the task limit, the run-request parser, the route choice and the Wayland wire format ([`userland/capsule_linux_proofs/src/linux/call/mod.rs:55`](../../userland/capsule_linux_proofs/src/linux/call/mod.rs#L55 "tasks"), `tasks`). Its 369 tests passed in the flake checks on this commit.

## See also

- [Linux programs](../using/linux-programs.md)
- [Local AI](../using/local-ai.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [IPC services](ipc-services.md)
