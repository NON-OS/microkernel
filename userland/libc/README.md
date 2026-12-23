# nonos_userland_libc

The userland libc: the crate almost every capsule links. The package is
`nonos_userland_libc`, imported as `nonos_libc`. It is `no_std` and exposes the
the syscall ABI of kernel as `extern "C"` functions named `mk_*`, plus the crypto
calls (`crypto_random`, `crypto_encrypt`, `crypto_hash` and the rest). 95
`Cargo.toml` files under `userland/` depend on it.

## What is in it

| Area | Modules |
|---|---|
| the trap | `syscall/raw`: a naked `syscall` trampoline on x86_64, a trap for aarch64, and a fallback that returns ENOSYS on anything else |
| syscall numbers | `syscall/numbers`: four ASCII bytes packed little-endian by `tag4`, so `MEXT` is exit |
| process, time, memory | `unistd`, `process`, `time`, `mem` (`mk_mmap`, `mk_munmap`) |
| IPC and services | `ipc`: `mk_ipc_send`, `mk_ipc_recv`, `mk_ipc_call`, `mk_ipc_reply`, `mk_service_lookup`, `mk_service_register` |
| devices | `broker`: claims, MMIO, IRQ, DMA, port I/O, PCI config |
| driver start | `bringup`: `start_driver` and `bring_up`, a bounded bring-up of 7 attempts with a doubling sleep capped at 3.2 s, then exit code `EXIT_ABSENT` (2) or `EXIT_GAVE_UP` (6) |
| surfaces and input | `graphics`, `surface_registry` |
| the Linux personality | `foreign*` |
| trust | `attest`, `capsule_verify`, `capsule_load`, `install_source`, `boot_slots`, `device_secret`, `enroll` |
| storage | `store`, `data` |

## Features

Both are on by default.

- `heap` registers a `#[global_allocator]`: up to 32 regions, each a
  `linked_list_allocator` heap, wrapped so that every freed block is zeroed with
  volatile stores before it is reused (`src/heap/`). `heap_init_sized(cap)` maps
  8 MiB (or `cap`, if smaller) and records `cap`; `heap_init` is a 16 MiB cap.
  When no region has room, the heap maps one more, doubling from 8 MiB and at
  most 64 MiB a step, never past the cap, and the block is taken again. A block
  larger than 64 MiB is mapped as 64 MiB pieces that must meet end to end, and
  is a null when they do not. Threads that run out at once wait for the one
  growing the heap; a null means the cap, the kernel or the 32-region table
  refused. A free goes back to the region whose range holds the block, found
  among at most 32. A freed block of 1 MiB or more may end a peak: whole
  free pages past 16 MiB kept free go back to the kernel as runs of 1 to
  64 MiB, each held as a block the allocator never touches, and the next
  shortage maps every run again at its address before it maps a new range.
  With memory short a run, or the rest of it, stays held until memory frees
  (`src/heap/park.rs`). `heap_grow(bytes)` maps more by hand and raises the cap by
  as much. `heap_stats().size` is the cap, the room a capsule budgets
  against, and `.mapped` what is mapped of it now. The tests are in
  `userland/mechanism_proofs/src/heap/`.
- `panic-handler` formats the panic into a 240-byte line, sends it with
  `mk_debug` and exits with 134. The kernel drops the line for a capsule without
  the Debug capability.

A capsule built against real `std` turns both off (`default-features = false`).

## Building

The crate is an `rlib`. The build compiles of each capsule it with `-Zbuild-std`
for `userland/x86_64-nonos-user.json` (`nonos-mk/capsule.mk`, and
`tools/nix/capsules.nix` under `nix build`).

See [the libc and std page](../../docs/userland/libc.md).
