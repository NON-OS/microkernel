# NONOS std platform layer

This directory holds the `std::sys` platform modules that make unmodified
`use std::...` Rust code build and run on NONOS. `apply.sh` copies them into
the pinned `rust-src` and patches the `cfg_select` selectors, keyed on
`target_vendor = "nonos"` so capsules that build only core+alloc are
unaffected. Build a std program with `toolchain/nonos-pack.sh <crate-dir>`
or package a crates.io app with `toolchain/nonos-package.sh`.

Two gotchas the scripts already handle, worth knowing when debugging:
cargo does not reliably notice edits to the sysroot std sources, so after
changing a PAL file run `cargo clean` in the app crate before rebuilding;
and a broken Homebrew python3 exits 0 without running anything, so apply.sh
prefers `/usr/bin/python3`.

## Status: real vs unsupported

Everything listed as real is backed by a syscall or an IPC service and is
exercised by `userland/capsule_std_proof` in the boot log. Everything else
returns `Unsupported` loudly; nothing pretends.

| Surface | State | Backing |
|---|---|---|
| heap (`alloc`) | real | dlmalloc over `MMAP`, spin-locked (thread-safe) |
| `println!` / stdout / stderr, panic messages | real | stdout by `MSOW` (MkStdoutWrite) and stderr by `MSEW` (MkStderrWrite), in 240-byte chunks. stderr goes by the stderr route of the process, which is its stdout route unless its parent piped stderr apart, sent it to the stderr of the parent, or dropped it. stdout goes where the process stdout route sends it: its own `stdout.<pid>` inbox, written to the serial console too only when the capsule holds Debug; its parent stdout; or nowhere. A full pipe its parent reads is waited on, never dropped; a pipe whose reader has gone is `BrokenPipe`, and `println!` reports it as on Unix. The message of a panic goes to stderr, so a parent reading the output of the child sees it |
| stdin | real | `MSRD` reads the kernel stdin channel of this process, fed by a launcher or a parent. The kernel read does not block: an empty read yields (`MYLD`) and asks again. A parent zero-length `MkProcInput` closes it, and the read then returns `-ENOENT`, which is end of input |
| `IsTerminal` | real | `MTTQ`: true for a standard stream the launcher said reaches its screen (`MTTY`); a stage feeding a pipe or a file, or a process no terminal started, gets false |
| `args` | real | `MKAR` |
| env vars | real | in-process map, seeded before `main` from the start header a launcher or parent sends; `Command` passes the environment of the parent with its changes |
| `current_dir`, `set_current_dir` | real | held by std (`pal/nonos/cwd.rs`), set from the `cwd=` of the start header, else, for a process that holds IPC, from the root `MkFileRoot` answers for it, of at most 255 bytes as in the C library (`pal/nonos/start_dir.rs`), changed by `chdir`; every relative path resolves against it |
| `current_exe` | real | `/capsules/<argv[0]>.elf`, or the `.elf` beside a path argv[0]; NotFound when no such image is in the store; `Command::new(current_exe()?)` starts the same program |
| `split_paths`, `join_paths` | real | `:` separated |
| `temp_dir` | real | `/tmp` seeded in the VFS store |
| time (`Instant`, `SystemTime`) | real, ms resolution | `SystemTime` is real wall time (`MTMS`, RTC-seeded at boot, NTP-corrected); `Instant` is the monotonic clock (`MMON`, TSC base, no NTP) so it never runs backwards |
| random | real | kernel entropy syscall |
| fs open/read/write/close | real | `vfs_pool` IPC (`OP_OPEN/READ/WRITE/CLOSE`) |
| fs seek/tell | real | `OP_SEEK` (added with this layer) |
| fs stat/metadata, `File::metadata` | real | `OP_STAT` (by path; open files re-stat their path) |
| fs mkdir/rmdir/unlink/truncate | real | `OP_MKDIR/RMDIR/UNLINK/TRUNCATE`. For a rooted caller the root gate refuses each folder at or above its file root, yet each is a folder: a mkdir of one the service refuses is EEXIST and a stat of one is a folder (`sys/fs/nonos/ops/root_dir.rs`), so `create_dir_all` walks past them as on Linux; the service is asked first and a refusal anywhere else stays a refusal |
| fs rename | real | `OP_RENAME` with rename(2) rules: a taken name is replaced in the same step (a file by a file, an empty directory by a directory), so a write to a temporary renamed over the real name is atomic; a directory never moves inside itself (`InvalidInput`), nor a file below its own name (`NotADirectory`); a file onto a directory is `IsADirectory`, a directory onto a file `NotADirectory`, onto a non-empty one `DirectoryNotEmpty` |
| file handles across threads | real | the file service keys a handle to the process (`MTGR`), not the thread that opened it, so a `File` opened on one thread is read, written and sought on any other; it is closed when the process ends, not when the opening thread does |
| sockets across threads | real | net.sockets keys a socket to the process (`MTGR`), so a `TcpStream`, `TcpListener` or `UdpSocket` made on one thread is used on any other, and lasts until the process ends |
| file times: `modified`, `accessed`, `created`, `set_times` | real | the store keeps three times per file, in milliseconds: modified (stamped on write and truncate), accessed (kept relatime, as Linux mounts by default: a read moves it when it is not newer than the modification, or a day old) and created (stamped once, moved by nothing). `set_times` and `File::set_times` set access and modification through `OP_SETTIMES`, leaving an unset one as it is; a time before 1970 is `InvalidInput`. `set_times_nofollow` sends `REQ_NOFOLLOW` ([`meta.rs:53`](sys/fs/nonos/ops/meta.rs#L53 "set_times_nofollow")), and at a link the store sets the access and modification times of the link itself for a process it lets use the link; any other is refused `PermissionDenied`, from EACCES where Linux sends EPERM. A time the store never knew (it had no clock yet) is an error, not 1970. The store does not keep times on disk: a file read back after a reboot carries the time it was loaded, so it reads as newer, never as older, than it is |
| fs readdir | real | `OP_LIST`, kept to the entries of the directory (the first name under `<dir>/`, once each; never empty, `.`, `..` or holding NUL); `DirEntry::path` is the full path and `metadata` lstats it. The listing is asked with `LIST_LINKS` ([`listing.rs:36`](sys/fs/nonos/listing.rs#L36 "body")), so a link this process made ends in a NUL and `DirEntry::file_type` reads it as a symlink ([`listing.rs:48`](sys/fs/nonos/listing.rs#L48 "children"), [`toolchain/nonos-std/sys/fs/nonos/dir.rs:73`](sys/fs/nonos/dir.rs#L73 "file_type")); a link of another process is listed as a plain name, as it may not follow it, so its `file_type` reads as a file and its `metadata` is refused. `std_pal_proofs` reads it from replies of the shipped list handler ([`vfs_readdir.rs:57`](../../userland/std_pal_proofs/tests/vfs_readdir.rs#L57 "a_link_reads_as_a_link")). Known limit: the store drops names over 255 bytes and stops a listing at 64 KiB without saying so, so a very large directory reads short until the store gains a continuation cursor |
| fs errors | mapped | a VFS errno is the raw OS error of the `io::Error` (`raw_os_error` gives it), and `sys/io/error/nonos/kind.rs` decodes it to the `ErrorKind` the unix std gives it (NotFound, AlreadyExists, PermissionDenied for EPERM and EACCES, ReadOnlyFilesystem, InvalidFilename, FilesystemLoop, ...) and `text.rs` words it as glibc does; EUCLEAN, an inconsistent store, is EIO; `std_pal_proofs` holds the table (`sys/pal/nonos/errno.rs`) to every errno `abi/` names and each kind and text to the host |
| `create_new` (O_EXCL) | real | the file service `O_EXCL`: the name is checked free and the file created in one request, so of two `create_new` of one name exactly one succeeds and the other is `AlreadyExists` |
| `set_permissions`, `Permissions::readonly` | real | `OP_CHMOD` (0o644/0o444, directories 0o755/0o555) and the writable flag of the store |
| `canonicalize` | real | the rule of realpath in the C library: each prefix below the file root (`MkFileRoot`) goes through `OP_READLINK` and a link is replaced by its target, so `..` climbs from the target; a prefix at or above the root is never asked; the fortieth link is `FilesystemLoop` (`sys/fs/nonos/ops/canon_walk.rs:45`). Below its root, a readlink refused to a rooted caller is decided by a stat that does not follow: a link there, or a refused stat, is an error, anything else is no link |
| file locks: `lock`, `lock_shared`, `try_lock`, `try_lock_shared`, `unlock` | real | `OP_LOCK`, flock(2) semantics held by the store against the open handle: shared by any number of handles or exclusive to one, let go on unlock, on close, or when the process ends. The store never waits: a conflicting lock answers `EAGAIN`, which `try_lock` reports as `WouldBlock`, and a blocking lock asks again 1 ms apart, backing off to 10 ms |
| `soft_link`, `read_link` | real | `OP_SYMLINK` and `OP_READLINK` (`sys/fs/nonos/ops/links.rs:48`, `sys/fs/nonos/ops/links.rs:35`): the target goes as written; where a link may stand and who may follow, read or move it is the rule of the store (`PermissionDenied` to a caller it refuses). `std::os::unix` is not built for this target, so the name std offers is the deprecated `std::fs::soft_link` |
| `symlink_metadata` | real | `OP_STAT` with `REQ_NOFOLLOW`; the store answers for the link itself with its link flag, and `is_symlink` reads it (`sys/fs/nonos/ops/stat.rs:35`) |
| hard link | Unsupported error | the store keeps none; the call answers `ErrorKind::Unsupported`, never a silent success |
| `remove_dir_all` | real | walks `read_dir`, then removes each entry; a link, given or met, is unlinked and its target left (`sys/fs/nonos/ops/remove_dir_all.rs:29`) |
| `File::duplicate` (`try_clone`) | real | dup(2): a second descriptor over the same vfs handle, so the copies share one offset and one lock, as an open file description does; the handle closes when the last of them drops |
| threads: spawn/join/sleep/yield | real | `MTSP` spawn, `MPAL`+`MYLD` polling join, sleep measured on the monotonic clock `MMON` (`pal/nonos/waits.rs`), as nanosleep on Linux: the wall clock `MTMS` is refused unless the kernel has both a TSC rate and a boot epoch, and is stepped by NTP. Sleep is a yield loop, and on a refused `MMON` it ends after one yield |
| thread-local (`thread_local!`) | real | per-thread key table, address carried in fs base via `MSTB`, restored by the scheduler per task |
| TLS destructors | real | dtor list run at thread exit / runtime cleanup |
| `Mutex`/`RwLock`/`Condvar`/`Once`/parking | real | std futex backends over the kernel wait queue (`MFTW`/`MFTK`): a waiter sleeps and a waker wakes it directly, so contention no longer spins a core. Each wait is capped so a raced wakeup self-heals; a timed wait runs out on `MMON`, never the wall clock |
| mpsc channels | real | thread parking above |
| `available_parallelism` | real | the cores online from the `MPST` (MkProcStat) header; one when the kernel refuses or answers out of range |
| thread names | real | `MkThreadName` (`MTNM`): `thread::Builder::name` and the name of the main thread label the thread of the kernel, cut to 16 bytes at a whole character, for a process list to show beside its pid. A label is readable only within its own process, by its supervisor, or by a holder of `AttestRead` or `ProcessControl`, so it carries nothing between processes. A name that is not UTF-8 or holds a control character leaves the label as it was: std `set_name` has no error to answer |
| detached thread stacks | freed | join frees at once; the stack of a detached thread is kept until a later spawn or join finds the thread gone (`MPAL`) and frees it |
| net `TcpStream` connect/read/write | real | `net.sockets` IPC through the userland stack, always a direct socket: this layer does not read the chosen network of the system (Nym, Tor or Direct) |
| net `TcpListener`, `UdpSocket` core | real | same service; IPv4 only. A bind to port 0 takes a free port of the dynamic range (49152-65535), tried from a random point, and `local_addr` names it |
| DNS (`ToSocketAddrs` by name) | real | `net.dns`, a lookup in the clear. A refused lookup is the error std on Linux makes of the getaddrinfo failure the C library reads the status as (`abi/services.toml` `[dns.status]` and `[dns.core_status]`): `Uncategorized`, "failed to lookup address information: " and the words of glibc for EAI_NONAME, EAI_AGAIN or EAI_FAIL (`transport/gai.rs`); a lookup `net.dns` never answered is EAI_AGAIN, and an answer too short to hold an address EAI_FAIL. A name is refused before the lookup as std on Linux refuses it: an empty one or one past 253 bytes is EAI_NONAME, as glibc answers, and one with a NUL byte `InvalidInput` |
| socket timeouts, nonblocking | real | TCP streams, UDP sockets and listeners keep them and apply them to every call; a lapse is ETIMEDOUT (`TimedOut`), and in nonblocking mode EAGAIN (`WouldBlock`), each the raw OS error |
| socket reads, accept | real | each read states its capacity, so nothing past the buffer of the caller is taken, and is numbered, so a read that lapsed asks for the same bytes again. net.sockets answers a read or accept with nothing yet at once, so std waits and asks again (1 ms, backing off to 10 ms) until data, its deadline, or for a stream `OP_POLL` saying the peer finished (end of stream). A poll that fails says nothing (the split stack does not serve it), and a reset reads as nothing yet until net.sockets reports one; the readiness-wait design will replace the asking |
| socket errors | mapped | each net.sockets status is the raw OS error of the errno `abi/services.toml` names for it (ECONNREFUSED, EADDRINUSE, ENOTCONN, EHOSTUNREACH, ...; NO_TRANSPORT by the call that met it), decoded as the unix std decodes it, the table shared with the C library |
| socket options | real or Unsupported | what the stack does is accepted (no Nagle delay, no linger, TTL 64) and anything else answers `Unsupported`; no broadcast or multicast |
| UDP datagrams | real | `recv` and `recv_from` hand back the payload, cut to the buffer as UDP cuts it, never split across reads; `recv_from` names the sender, from the six bytes the UDP service puts ahead of each datagram; a connected socket takes its peer datagrams only; `send_to` leaves the peer of a connected socket as it was; `send` with no peer is `NotConnected` |
| local address of a stream, peer of an accepted stream | Unsupported error / 0.0.0.0:0 | net.sockets does not report them; `accept` must return an address and gives 0.0.0.0:0 |
| `try_clone` (`TcpStream`, `TcpListener`, `UdpSocket`) | real | a second value over the same net.sockets handle: its descriptor dup'd (the handle closes with the last copy), and its timeouts, nonblocking mode, connected peer and read number shared, as dup(2) descriptors share them on Linux. A stream reads and peeks are one at a time across its copies, so two readers never take one read number and are never handed the same bytes |
| `peek`, `peek_from` | real | net.sockets' `PEEK` (op 18) takes the bytes off the transport and holds them for the next read of the socket, so a peek shows what that read will return and leaves it there: the front of a stream (waiting as a read does, 0 only at the end of the stream), or a datagram whole with its sender. A read whose answer was lost comes first, and a peek shows it. A connected UDP socket `peek` drops a datagram from anyone but its peer, as `recv` does. Held bytes make the socket readable to `POLL` and `WATCH` |
| `TcpStream::shutdown` | real | net.sockets' `SHUTDOWN` (op 19). The write half asks net.tcp to send FIN after what was written (its op 8, which net.core and the split stack both serve) and the stream stays readable until the peer finishes; a write after it is `BrokenPipe`. A shut read half reads as the end of the stream at once, and what it had yet to read is dropped |
| IPv6, multicast | unsupported | userland stack is IPv4 |
| `process::Command` | real | `MkProcSpawn`: the four signed files of the program from a path, or for a bare name from the first directory of the `PATH` the child will see that holds it (`sys/process/nonos/search.rs`; an empty entry is never the working directory), else `/capsules/<name>`, verified by the kernel and bounded inside the caller; needs `ProcessSpawn`, and a caller without it gets EPERM, the raw OS error the capability gate of `MkProcSpawn` answers, without making the call. Piped stdin (closed on drop), stdout and stderr, `wait`, `try_wait`, `kill`, `output`. The parent names the stdout and stderr routes of the child at spawn and the kernel keeps to them from the first write of the child: a piped stream makes the child wait when it is full (nothing written is lost), and is read with `MkProcOutput` or `MkProcError`; an inherited one goes to the stream of that name of this process; a null one goes nowhere. `output` reads both pipes at once, taking from whichever has bytes, so a child that fills its stderr pipe is never left blocked. An inherited stdin reads through to the stdin of this process: the child reads what this process would, as a Unix child shares the stdin of its parent. The kernel routes a stream only to a pipe, to the stream of the same name of the parent, or nowhere, so a file, a pipe of another child, the stdout of a child sent to the stderr of this process, or its stderr to the stdout of this process while its stdout goes elsewhere, is given a pipe and carried by a relay thread (`sys/process/nonos/relay.rs`). `wait` joins the relays, so it returns once everything the child wrote has reached its file, and returns an error a relay met. A child that stops reading a stdin fed from a pipe of another child leaves the rest dropped, so the child feeding it is never left blocked; a pipe given the wrong way round (a stdin pipe as an output) is `InvalidInput`. A program with no certificate beside it is one this machine built (the build scripts of cargo and test binaries): a caller holding `LocalSign` vouches for it with `MLSG` over the ELF and the local ceiling (CoreExec, IPC, Memory, FileSystem) cut to its own caps, and starts it in the local form of `MkProcSpawn`. The child reaches the file service alone, below a file root: `NONOS_FILE_ROOT` from the environment of the child, or else its working directory, never wider than the root of this process. It starts nothing and reaches no network. Without `LocalSign` it is asked for in the copy form of `MkProcSpawn`, which the kernel admits only as the program of this process byte for byte (A1.1) and refuses for any other (`sys/process/nonos/program.rs`). A spawn the kernel refuses returns the errno `MkProcSpawn` answered as the raw OS error (`sys/process/nonos/calls.rs`), as `execve` and `posix_spawn` give theirs: the kernel errnos are the Linux numbers (`abi/syscalls.toml` `[errors]`), so ENOENT, EACCES, ENOEXEC, E2BIG, ENOMEM, EAGAIN and the rest read as on Linux, in the words of glibc. EACCES stands for a program the kernel did not admit and for every failure to install an admitted one (`src/syscall/microkernel/proc_spawn/errno.rs:42`); the serial log of the kernel tells them apart. Arguments and environment past 32768 bytes are E2BIG, and a wait on a pid that is no child ECHILD, raw as well. `std_pal_proofs` holds every errno the source of the call names, and every one `[errors]` names, to its raw OS error |
| backtraces (`Backtrace::capture`, `RUST_BACKTRACE`) | real, with unwinding | a program built with `panic_unwind` (`CAPSULE_BUILD_STD`) walks its stack with the `unwinding` crate `_Unwind_Backtrace` over its own `.eh_frame_hdr` (`backtrace/nonos.rs`, put in place by `apply.sh`); each frame is its address, as the image is stripped of symbols, to be named with the unstripped build (`addr2line`). A program built with `panic=abort` has no frame table, and its `Backtrace::status` says unsupported rather than show a wrong one |
| stack overflow guard pages | real | each thread stack is its own mapping between two unmapped guard pages (`MkMmap` `MAP_GUARDED`); the inline stack probes of the target touch every page of a large frame, so an overflow faults at the guard. The stack of the main thread is the kernel |
| unwinding | real, opt-in | a capsule naming `panic_unwind` in its build-std (`CAPSULE_BUILD_STD`) is built with `-Cpanic=unwind` and `--eh-frame-hdr`; the pure-Rust `unwinding` crate unwinds it, finding the image `.eh_frame_hdr` at start through `PT_GNU_EH_FRAME` (sys/pal/nonos/unwind.rs). `catch_unwind` catches, and libtest runs tests in process. Every other capsule is `panic=abort` |

## Kernel pieces this layer leans on

- `MSTB` (MkSetTls): validates the base as readable user memory, stores it
  in the PCB, writes MSR_FS_BASE. The x86_64 scheduler restores the PCB
  value on every switch into a task, which both carries per-thread TLS and
  scrubs the base of the previous capsule. aarch64/riscv64 return failure until
  their trap frames carry the TLS slot; nothing fakes success there.
- `MTSP` (MkThreadSpawn): a new schedulable task sharing the caller
  address space (CR3 fallback in the switch paths) and capability set.
  Thread teardown is pid-scoped and frees none of the shared space.

## Keyboard input (companion work)

Shift, caps lock and national layouts resolve inside the keyboard drivers
through the shared `userland/nonos_keymap` crate (US, UK, DE QWERTZ,
FR AZERTY, ES, IT), so the PS/2 and USB HID paths agree on every rule.
Ctrl+Alt+Space cycles the layout at runtime. Known gaps: the ISO 102nd
key (PS/2 0x56 / HID 0x64) is unmapped on both paths, dead keys arrive
as plain characters (no composition), and caps lock does not capitalize
non-ASCII letters.

## Proofs

- Host: `userland/fs_proofs` includes the real VFS store source and covers
  the seek semantics among its tests (`cargo test`; `nix flake check` runs it
  as `proofs-fs_proofs`).
- Boot: `capsule_std_proof` prints one PASS/FAIL line per subsystem
  (crates.io code, threads+channels+mutex, env, fs incl. seek, file times,
  locks and duplicated handles, TCP socket against a host responder) and is spawned through the signed, attested
  capsule path.

The handbook page for this layer is
[userland/libc-and-std.md](../../docs/userland/libc.md).
