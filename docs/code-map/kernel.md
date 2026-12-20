# Code map: the kernel

`src/` is the kernel crate: a `no_std` Rust microkernel whose crate root declares 26 top-level modules [`src/lib.rs:80`](../../src/lib.rs#L80 "arch"), plus the binary entry `kernel_entry` [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"). Each module has an [internals](../internals/README.md) page that maps its subtree; this page gives sizes and the door to each. Back to the [code map](README.md).

Sizes are tracked files and newline counts from `git ls-files`, every file included, binary files too, taken on 2026-12-20. A module counts every file under `src/<module>/`; a root file counts itself. The [internals index](../internals/README.md) counts Rust files only, and on 2026-12-20 its figures no longer match the tree (for example 232 files for `kernel_core`, where the tree holds 239 Rust files).

| Module | What it is | Files | Lines | Internals |
|---|---|--:|--:|---|
| `src/lib.rs` | The crate root that declares the modules | 1 | 105 | [README.md](../internals/README.md) |
| `src/nonos_main.rs` | The binary entry: `kernel_entry`, which the loader jumps to | 1 | 121 | [boot.md](../internals/boot.md) |
| `src/profile_guards.rs` | Compile-time refusals for the lab and development profiles | 1 | 93 | [refusals](../../src/profile_guards.rs#L17 "refusals") |
| `src/boot/` | Takes the loader handoff and brings the core systems up | 69 | 3,515 | [boot.md](../internals/boot.md) |
| `src/entry/` | The out-of-memory and early-panic handlers | 4 | 180 | [boot.md](../internals/boot.md#entry) |
| `src/kernel_core/` | Init order, process spawn, the microkernel main loop | 239 | 13,874 | [kernel-core.md](../internals/kernel-core.md) |
| `src/process/` | Processes, the scheduler, exit and teardown | 320 | 19,810 | [process.md](../internals/process.md) |
| `src/sched/` | The scheduler facade over `process::scheduler` | 2 | 84 | [process.md](../internals/process.md#sched) |
| `src/smp/` | Starting and parking the other CPUs | 101 | 5,484 | [process.md](../internals/process.md#smp) |
| `src/interrupts/` | Interrupt and exception handlers above the arch vectors | 114 | 5,658 | [interrupts.md](../internals/interrupts.md) |
| `src/syscall/` | The syscall boundary: numbers, dispatch, per-call contracts | 515 | 28,560 | [syscall.md](../internals/syscall.md) |
| `src/usercopy/` | The checked copy across the user and kernel boundary | 19 | 985 | [syscall.md](../internals/syscall.md#usercopy) |
| `src/capabilities/` | The capability bits and the word a capsule carries | 61 | 4,587 | [capabilities.md](../internals/capabilities.md) |
| `src/ipc/` | The kernel inboxes capsules send messages through | 31 | 1,998 | [ipc.md](../internals/ipc.md) |
| `src/memory/` | Frames, paging, address spaces, the heap | 555 | 27,256 | [memory.md](../internals/memory.md) |
| `src/arch/` | Everything CPU-specific; x86_64 is the release target | 2,288 | 124,432 | [arch.md](../internals/arch.md) |
| `src/hardware/` | The broker through which driver capsules claim devices | 1,167 | 59,756 | [hardware.md](../internals/hardware.md) |
| `src/bus/` | The bus abstraction the broker enumerates | 26 | 1,433 | [hardware.md](../internals/hardware.md#bus) |
| `src/drivers/` | The few drivers the kernel keeps for its own boot | 116 | 7,182 | [hardware.md](../internals/hardware.md#drivers) |
| `src/security/` | Capsule manifests, the spawn gate, the TPM, attestation posture | 548 | 32,029 | [security.md](../internals/security.md) |
| `src/crypto/` | Signature, hash and STARK primitives | 353 | 24,030 | [crypto.md](../internals/crypto.md) |
| `src/fs/` | The encrypted data volume | 183 | 9,533 | [fs.md](../internals/fs.md) |
| `src/elf/` | The ELF loader that lays a capsule out in memory | 79 | 3,064 | [elf.md](../internals/elf.md) |
| `src/services/` | The service registry and restart policy | 64 | 3,891 | [services.md](../internals/services.md) |
| `src/userspace/` | Init: the order capsules start in, and the supervisor | 525 | 26,084 | [userspace.md](../internals/userspace.md) |
| `src/thought/` | A running model as a kernel object | 11 | 508 | [thought](../internals/thought.md) |
| `src/sys/` | Low-level facilities shared across the kernel | 160 | 7,962 | [support.md](../internals/support.md#sys) |
| `src/time/` | The monotonic clock | 5 | 221 | [support.md](../internals/support.md#time) |
| `src/log/` | The serial log | 21 | 1,103 | [support.md](../internals/support.md#log) |
| Total | | 7,579 | 413,538 | |

## How the modules layer

The [module layers](../internals/module-layers.md) page groups these into boot, core, mechanisms, platform, hardware, data and support, and [module dependencies](../internals/module-dependencies.md) draws the main call paths. `arch` is the largest module; x86_64 is the only release target and any other architecture is refused at compile time unless `nonos-arch-preview` is set [`src/lib.rs:29`](../../src/lib.rs#L29 "nonos-arch-preview").

## Limits

- `thought` is in the tree, not yet gated, and no kernel path calls it ([thought](../internals/thought.md)); its design is on the [roadmap](../roadmap/thought.md).
- Sizes include non-Rust files under a module (assembly, linker fragments, tests).

## Check it yourself

```sh
for m in $(git ls-files src | awk -F/ '{print $2}' | sed 's/\.rs$//' | sort -u); do echo "$m $(git ls-files -z src/$m src/$m.rs | xargs -0 cat | wc -l)"; done
```
