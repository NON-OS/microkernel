# libc and the Rust runtimes

A [capsule](../overview/glossary-boot-root-record.md#capsule) reaches the kernel through one of three userland layers; each is described below with what it implements, what it leaves out and which capsules use it.

| Layer | Where | Used by |
|---|---|---|
| `nonos_libc` | `userland/libc/` | almost every capsule |
| the `std` platform layer | `toolchain/nonos-std/`, `toolchain/nonos-rt/` | 17 capsules written against `std` |
| the native runtime and SDK | `userland/nonos_runtime/`, `userland/sdk/` | no capsule in this release |

## nonos_libc

Despite the name, `nonos_libc` is not a C library. It is a `no_std` Rust crate, package `nonos_userland_libc` with library name `nonos_libc`, built as an rlib ([`userland/libc/Cargo.toml:21-37`](../../userland/libc/Cargo.toml#L21-L37 "nonos_libc"), `nonos_libc`). It has no file descriptors, no `errno` variable and no POSIX calls. What it offers is the NONOS system call interface as plain functions, most of them `extern "C"` and named `mk_*`, for example `mk_ipc_call` ([`userland/libc/src/ipc/call.rs:20-29`](../../userland/libc/src/ipc/call.rs#L20-L29 "mk_ipc_call")).

Of the 191 capsules with a `Capsule.mk` (2026-12-20), 148 name it in their `Cargo.toml`. 35 have no `Cargo.toml` in their capsule directory: the `Capsule.mk` builds them from upstream source or with another toolchain, as for the runtime tests, Go, Zig, CPython and the upstream Rust tools. Eight have a `Cargo.toml` that does not name it: `capsule_egui_proof`, which reaches the crate through `app_skeleton`, `capsule_std_proof` and `capsule_std_tests`, plain `std` programs, `capsule_spawn_proof`, `capsule_sh`, `capsule_recon_probe`, `capsule_wasm_spec`, and `capsule_nonos_install`, written in assembly with an empty `[dependencies]` table ([`userland/capsule_nonos_install/Cargo.toml:19-24`](../../userland/capsule_nonos_install/Cargo.toml#L19-L24 "nonos_install"), `nonos_install`).

### How a call reaches the kernel

On x86_64 a naked function moves the call number into `rax` and the six arguments into `rdi`, `rsi`, `rdx`, `r10`, `r8` and `r9`, then executes `syscall` ([`userland/libc/src/syscall/raw/x86_asm.rs:18-38`](../../userland/libc/src/syscall/raw/x86_asm.rs#L18-L38 "syscall"), `raw_syscall_asm`). On aarch64 the number goes in `x8`, the arguments in `x0` to `x5`, and the call is `svc #0` ([`userland/libc/src/syscall/raw/aarch64.rs:33-61`](../../userland/libc/src/syscall/raw/aarch64.rs#L33-L61 "syscall"), `raw`). Any other architecture gets a stub that returns -38, ENOSYS, without trapping ([`userland/libc/src/syscall/raw/fallback.rs:17-27`](../../userland/libc/src/syscall/raw/fallback.rs#L17-L27 "syscall"), `raw`).

Call numbers are four-character tags packed into an integer, so `MICL` is the IPC call ([`userland/libc/src/syscall/numbers/ipc.rs:20-27`](../../userland/libc/src/syscall/numbers/ipc.rs#L20-L27 "N_MK_IPC_CALL"), `N_MK_IPC_CALL`). A negative return is a negative errno. The numbers and their capability gates are in [ABI: system calls](../abi/syscalls.md).

### What it covers

The crate root re-exports one module per area ([`userland/libc/src/lib.rs:142-204`](../../userland/libc/src/lib.rs#L142-L204 "mk_ipc_call"), `mk_ipc_call`):

| Area | Functions |
|---|---|
| IPC and services | `mk_ipc_send`, `mk_ipc_recv`, `mk_ipc_call`, `mk_ipc_call_timeout`, `mk_ipc_recv_from`, `mk_ipc_reply`, `mk_ipc_send_to_pid`, `mk_service_lookup`, `mk_service_register` |
| memory | `mk_mmap`, `mk_munmap`, and a heap (below) |
| processes | `mk_args`, `mk_getpid`, `mk_kill`, `mk_pid_alive`, `mk_wait`, `mk_exit`, `mk_yield` |
| threads | `mk_thread_spawn`, which starts a thread in the same process at an entry and a stack the caller provides |
| time | `mk_time_millis`, `mk_time_rtc`, `mk_uptime_ms`, `mk_time_adjust` |
| cryptography | `crypto_random`, `crypto_hash`, `crypto_encrypt`, `crypto_decrypt`, HKDF, HMAC, Keccak-256, X25519 |
| [hardware broker](../overview/glossary-hardware-broker.md#hardware-broker) | device claim and release, MMIO, IRQ, DMA and port I/O for [driver capsules](../overview/glossary-dma-pool.md#driver-capsule) |
| graphics and input | surface register, attach, share and present, input events |
| capsules and apps | `mk_capsule_load`, `mk_capsule_verify`, `mk_app_install`, `mk_app_launch`, `mk_spawn_instance`, `mk_tool_run` |
| storage | `mk_store_read`, `mk_store_write`, the [data volume](../overview/glossary-claim-epoch.md#data-volume) calls |
| Linux guests | the `mk_foreign_*` calls the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) uses |
| logging | `mk_debug`, one line of at most 256 bytes on the serial log, refused to a capsule without Debug |
| other | reboot and shutdown, attestation queries, capability checks, process statistics, the terminal standard streams |

The 256-byte bound is `MAX_LEN` in the kernel handler ([`src/syscall/microkernel/debug.rs:39-47`](../../src/syscall/microkernel/debug.rs#L39-L47 "MAX_LEN"), `MAX_LEN`). Having a function does not mean a capsule may call it. Each call has a gate in the kernel, most of them a capability, and a capsule that fails it gets an error back; see [Manifests and capabilities](manifests-and-capabilities.md).

### Heap and panics

With the default `heap` feature the crate registers a global allocator over `linked_list_allocator` ([`userland/libc/Cargo.toml:40-42`](../../userland/libc/Cargo.toml#L40-L42 "linked_list_allocator"), `heap`). The allocator zeroes every block as it is freed, with volatile writes the compiler cannot remove, so copies of secrets do not outlive their drop ([`userland/libc/src/heap/zero_on_free.rs:74-89`](../../userland/libc/src/heap/zero_on_free.rs#L74-L89 "dealloc"), `dealloc`). `heap_init` maps 16 MiB ([`userland/libc/src/heap/init.rs:25-40`](../../userland/libc/src/heap/init.rs#L25-L40 "INITIAL_HEAP_SIZE"), `INITIAL_HEAP_SIZE`). A capsule that needs more calls `heap_init_sized` first; a region over 1 GiB is mapped in 1 GiB pieces, because the kernel maps at most that much per call ([`userland/libc/src/heap/span.rs:65-66`](../../userland/libc/src/heap/span.rs#L65-L66 "PIECE"), `PIECE`; [`src/syscall/microkernel/memory/consts.rs:23`](../../src/syscall/microkernel/memory/consts.rs#L23 "MAX_MMAP_SIZE"), `MAX_MMAP_SIZE`).

With the default `panic-handler` feature, a panic writes one `[PANIC]` line with the location and message through `mk_debug` and exits with status 134 ([`userland/libc/src/panic.rs:45-47`](../../userland/libc/src/panic.rs#L45-L47 "mk_debug"), `mk_exit`). A capsule without Debug leaves only the exit status. A `std` capsule that links the crate turns both features off and keeps the `std` allocator and panic runtime, as `capsule_mdview` does in its `nonos_libc` dependency ([`userland/capsule_mdview/Cargo.toml:21`](../../userland/capsule_mdview/Cargo.toml#L21 "nonos_libc")).

### What it does not do

- No C header. The build does produce a static archive, `libnonos_libc.a` ([`mk/20-build.mk:346`](../../mk/20-build.mk#L346 "USERLAND_LIBC"), `USERLAND_LIBC`), but no header file ships beside it and no capsule in this release is written in C.
- No file API. Files are reached through the `vfs_pool` service over IPC; see [IPC services](ipc-services.md).
- No signals, `fork` or `exec` for the calling capsule. The `mk_foreign_*` calls act on Linux guests, not on the caller, and a capsule that wants another program started asks the kernel through a launcher call such as `mk_app_launch` or `mk_tool_run`.
- On riscv64 every call returns ENOSYS, through the stub above.

## Rust std for capsules

Seventeen capsules are ordinary Rust programs that use `std`. Seven are compiled from their own directory with `-Zbuild-std=std,panic_abort`: `std_proof`, `install-cli`, `egui_proof`, `mdview`, `qrgen`, `shield` and the development test `shield-vectors`. The other ten are built by rules of their own in `mk/20-build.mk` and copied in: nine unmodified crates.io programs, `ripgrep`, `sd` and the seven tools in `userland/apps.list`, and `tokio-smoke`, a test of the async runtime built from source in `userland/upstream-src/` with patches to `mio`, `socket2` and `tokio` ([`mk/20-build.mk:501-504`](../../mk/20-build.mk#L501-L504 "tokio"), `UPSTREAM_TOKIO_SMOKE_SRC`). Every one of them links the start object built from `toolchain/nonos-rt` ([`mk/20-build.mk:350-355`](../../mk/20-build.mk#L350-L355 "NONOS_RT_OBJ"), `NONOS_RT_OBJ`; [`nonos-mk/capsule.mk:139-140`](../../nonos-mk/capsule.mk#L139-L140 "NONOS_RT_OBJ"), `NONOS_RT_OBJ`).

The platform layer in `toolchain/nonos-std/sys/` gives `std` its NONOS backends: allocation, arguments, environment, files over `vfs_pool`, sockets over `net.sockets` and `net.dns`, random numbers, threads, thread-local keys, time and standard I/O. Some parts are missing or refused:

- Symbolic links are made and read through `vfs_pool` (`OP_SYMLINK`, `OP_READLINK`); a hard link returns `Unsupported`, because the [file store](../overview/glossary-dma-pool.md#file-store) keeps one name per file ([`toolchain/nonos-std/sys/fs/nonos/ops/links.rs:35-60`](../../toolchain/nonos-std/sys/fs/nonos/ops/links.rs#L35-L60 "unsupported"), `link`). In C, `link` and `linkat` answer the errno Linux gives before its EPERM ([`userland/nonos_musl/overlay/src/nonos/hard_link.c:116`](../../userland/nonos_musl/overlay/src/nonos/hard_link.c#L116 "__nonos_linkat"), `__nonos_linkat`).
- `std::process::Command` starts a signed program with `MkProcSpawn` as a child of the caller, which needs ProcessSpawn; without it `spawn` answers `PermissionDenied` ([`toolchain/nonos-std/sys/process/nonos.rs:17-31`](../../toolchain/nonos-std/sys/process/nonos.rs#L17-L31 "ProcessSpawn"), `spawn`).
- `TcpStream` goes to `net.sockets` and DNS to `net.dns` by name ([`toolchain/nonos-std/sys/net/connection/nonos/transport/consts.rs:21-24`](../../toolchain/nonos-std/sys/net/connection/nonos/transport/consts.rs#L21-L24 "SK_NAME"), `SK_NAME`). A `std` capsule still needs Network for either service to answer it.
- `TcpStream` opens a plain stream socket, kind 1 ([`toolchain/nonos-std/sys/net/connection/nonos/tcp_stream/connect.rs:51`](../../toolchain/nonos-std/sys/net/connection/nonos/tcp_stream/connect.rs#L51 "open_socket"), `connect_addr`), and `net.sockets` asks the network chosen for the app before it connects: off Direct a stream is carried through Tor or Nym and a datagram connect is refused ([`userland/capsule_net_sockets/src/server/handlers/addr_route.rs:57-64`](../../userland/capsule_net_sockets/src/server/handlers/addr_route.rs#L57-L64 "E_NO_TRANSPORT"), `addr_route`). Direct, a name resolves through `net.dns` to one IPv4 address; off Direct `net.dns` refuses, and the name is given an address of the process that a connect sends on by name ([`toolchain/nonos-std/sys/net/connection/nonos/dns.rs:57`](../../toolchain/nonos-std/sys/net/connection/nonos/dns.rs#L57 "DNS_NOT_DIRECT"), `lookup_host`).

`remove_dir_all` is implemented, by walking the directory ([`toolchain/nonos-std/sys/fs/nonos/ops/remove_dir_all.rs:27-38`](../../toolchain/nonos-std/sys/fs/nonos/ops/remove_dir_all.rs#L27-L38 "remove_dir_all"), `remove_dir_all`).

## The native runtime

`nonos_runtime` is a second, smaller stack beside `nonos_libc` that does not depend on it. It ties together `nonos-abi`, `nonos-alloc`, `nonos-panic`, `nonos-cap`, `nonos-ipc`, `nonos-service`, `nonos-surface` and `nonos-log` ([`userland/nonos_runtime/Cargo.toml:20-31`](../../userland/nonos_runtime/Cargo.toml#L20-L31 "nonos_runtime"), `nonos_runtime`).

- `nonos_main!` emits `_start`, which calls `run` ([`userland/nonos_runtime/src/macros.rs:21-25`](../../userland/nonos_runtime/src/macros.rs#L21-L25 "_start"), `nonos_main`).
- `run` calls `boot`, then the entry function, then the cleanup hooks, and exits with 0; a failed `boot` exits with 1 ([`userland/nonos_runtime/src/run.rs:19-26`](../../userland/nonos_runtime/src/run.rs#L19-L26 "run_cleanup"), `run_cleanup`).
- `boot` maps a fixed 16 MiB heap ([`userland/nonos_alloc/src/init.rs:24`](../../userland/nonos_alloc/src/init.rs#L24 "INITIAL_HEAP_SIZE"), `INITIAL_HEAP_SIZE`) and records the [capability word](../overview/glossary-boot-root-record.md#capability-word) the program says it has (`userland/nonos_runtime/src/boot.rs:20-24`, `set_granted`). The record is informational: the kernel enforces the word from the signed [manifest](../overview/glossary-linux-personality.md#manifest), whatever the program records.

No capsule in this release uses it. Its users are the crates in `userland/nonos_examples/` and three crates of the SDK, and no `Capsule.mk` builds any of them.

## The SDK

`userland/sdk/` holds nine crates and two example apps: `nonos_sdk`, `nonos_prelude`, `nonos_app`, `nonos_window`, `nonos_ui`, `nonos_appkit`, `nonos_desktop`, `nonos_font` and `nonos_std`. The last is a `no_std` library shaped like `std` and built on `nonos_libc`, not on the runtime. No `Capsule.mk` builds an SDK crate, so no SDK app is signed, enrolled or in an image. The one capsule crate that uses one, `capsule_gui_proof`, depends on `nonos_std` and has no `Capsule.mk` either ([`userland/capsule_gui_proof/Cargo.toml:25`](../../userland/capsule_gui_proof/Cargo.toml#L25 "nonos_std"), `nonos_std`). Every capsule with a row in `LAUNCHER_APPS`, the table of the apps the shell opens, is built on `nonos_app_skeleton` instead, the path [Writing an app](writing-an-app.md) follows.

## The toolkit

`userland/toolkit/` is the drawing library the desktop apps link, and the same crate builds a small `toolkit` service capsule ([`userland/toolkit/Cargo.toml:12-18`](../../userland/toolkit/Cargo.toml#L12-L18 "toolkit"), `nonos_toolkit`). Because it is linked into each app, its drawing code runs in that app process, with that app capabilities. Twenty-five crates directly under `userland/` name it in their `Cargo.toml`, `app_skeleton`, the shared base of the desktop apps, among them.

## See also

- [ABI: system calls](../abi/syscalls.md)
- [ABI: errors](../abi/errors.md)
- [IPC services](ipc-services.md)
- [Toolchain](../build/toolchain.md)
- [Userland](README.md)
