# Kernel internals: the source map

This section maps the kernel source tree itself: one page for each top-level module under `src/`, what it is responsible for, the shape of its subtree, its most important types and entry points with the file and line where each lives, and how it wires to the rest of the kernel. It is the companion of the developer to the behavior pages under [Kernel](../kernel/README.md): those say what the kernel does, these say where in the tree it is done.

## The pages

| page | what it covers |
|---|---|
| [module-layers.md](module-layers.md) | the modules grouped into layers, in one diagram |
| [module-dependencies.md](module-dependencies.md) | the main call paths between modules |
| [boot.md](boot.md) | `boot` and `entry` |
| [kernel-core.md](kernel-core.md) | `kernel_core` |
| [process.md](process.md) | `process`, `sched` and `smp` |
| [interrupts.md](interrupts.md) | `interrupts` |
| [syscall.md](syscall.md) | `syscall` and `usercopy` |
| [capabilities.md](capabilities.md) | `capabilities` |
| [ipc.md](ipc.md) | `ipc` |
| [memory.md](memory.md) | `memory` |
| [arch.md](arch.md) | `arch` |
| [hardware.md](hardware.md) | `hardware`, `bus` and `drivers` |
| [hardware-broker-gate.md](hardware-broker-gate.md) | the broker gate in `hardware` |
| [hardware-wiring.md](hardware-wiring.md) | how `hardware` is wired to the rest of the kernel |
| [security.md](security.md) | `security` |
| [crypto.md](crypto.md) | `crypto` |
| [fs.md](fs.md) | `fs` |
| [elf.md](elf.md) | `elf` |
| [services.md](services.md) | `services` |
| [userspace.md](userspace.md) | `userspace` |
| [support.md](support.md) | `sys`, `time` and `log` |
| [thought.md](thought.md) | `thought`: a running model as a kernel object, its KV page rule and its grant filter |

## The modules

Every file and line this section names is read from the current source. When a page and the code disagree, the code is what runs; line numbers drift as the tree changes, so each anchor names the function or type as well, which is what to search for if the line has moved.

NONOS is a `no_std` Rust microkernel. The crate root is `src/lib.rs`, which is where the 26 top-level modules below are declared ([`src/lib.rs:80-105`](../../src/lib.rs#L80-L105 "arch")). x86_64 is the only release target: any other architecture is refused at compile time unless the `nonos-arch-preview` feature is set (`src/lib.rs:30-34`).

Sizes are Rust files and lines under each module directory, counted from `git ls-files` on 2026-12-14.

| Module | Path | Files | Lines | What it is | Page |
|---|---|--:|--:|---|---|
| boot | `src/boot/` | 69 | 3,515 | Takes the loader handoff and brings the core systems up | [boot.md](boot.md) |
| entry | `src/entry/` | 4 | 180 | The out-of-memory and early-panic handlers the crate installs | [boot.md](boot.md#entry) |
| kernel_core | `src/kernel_core/` | 232 | 13,226 | Init order, process spawn, the microkernel main loop | [kernel-core.md](kernel-core.md) |
| process | `src/process/` | 313 | 19,077 | Processes, the scheduler, exit and teardown, foreign frames | [process.md](process.md) |
| sched | `src/sched/` | 2 | 84 | The thin scheduler facade over `process::scheduler` | [process.md](process.md#sched) |
| smp | `src/smp/` | 94 | 5,152 | Starting and parking the other CPUs | [process.md](process.md#smp) |
| interrupts | `src/interrupts/` | 113 | 5,608 | The interrupt and exception handlers above the arch vectors | [interrupts.md](interrupts.md) |
| syscall | `src/syscall/` | 505 | 27,546 | The syscall boundary: numbers, dispatch, per-call contracts | [syscall.md](syscall.md) |
| capabilities | `src/capabilities/` | 60 | 4,521 | The capability bits and the word a capsule carries | [capabilities.md](capabilities.md) |
| ipc | `src/ipc/` | 31 | 1,998 | The kernel inboxes capsules send messages through | [ipc.md](ipc.md) |
| usercopy | `src/usercopy/` | 19 | 985 | The checked copy across the user/kernel boundary | [syscall.md](syscall.md#usercopy) |
| memory | `src/memory/` | 555 | 27,262 | Frames, paging, address spaces, the heap | [memory.md](memory.md) |
| arch | `src/arch/` | 2278 | 122,645 | Everything specific to a CPU: x86_64 is the release target | [arch.md](arch.md) |
| hardware | `src/hardware/` | 1166 | 59,724 | The broker through which driver capsules claim devices | [hardware.md](hardware.md) |
| bus | `src/bus/` | 27 | 1,452 | The bus abstraction the broker enumerates over | [hardware.md](hardware.md#bus) |
| drivers | `src/drivers/` | 116 | 7,182 | The few drivers the kernel keeps for its own boot | [hardware.md](hardware.md#drivers) |
| security | `src/security/` | 530 | 30,593 | Capsule manifests, the TPM, attestation posture | [security.md](security.md) |
| crypto | `src/crypto/` | 345 | 23,914 | The signature, hash and STARK primitives | [crypto.md](crypto.md) |
| fs | `src/fs/` | 183 | 9,533 | The encrypted data volume | [fs.md](fs.md) |
| elf | `src/elf/` | 79 | 3,070 | The ELF loader that lays a capsule out in memory | [elf.md](elf.md) |
| services | `src/services/` | 63 | 3,424 | The service registry and restart policy | [services.md](services.md) |
| userspace | `src/userspace/` | 523 | 25,885 | Init: the order capsules start in and the supervisor | [userspace.md](userspace.md) |
| sys | `src/sys/` | 160 | 7,962 | Low-level system facilities shared across the kernel | [support.md](support.md#sys) |
| time | `src/time/` | 5 | 221 | The monotonic clock the kernel reads | [support.md](support.md#time) |
| log | `src/log/` | 21 | 1,103 | The serial log everything writes to | [support.md](support.md#log) |
| thought | `src/thought/` | 11 | 508 | A running model as a kernel object: its KV page rule and grant filter | [thought.md](thought.md) |

## How to read a page

Each page has the same five parts: what the module is for; its subtree, two levels deep, so the directory names map to responsibilities; the key types and functions, each with `path:line` and what it does; how execution reaches the module and what it reaches in turn; and a see-also to the behavior pages and the neighboring modules. Read a page top to bottom for the module whole, or jump to the key-items table to find where one thing lives.

## See also

- [Architecture](../overview/architecture.md): the whole system in one diagram, from firmware to a running capsule.
- [Kernel](../kernel/README.md): the behavior pages: what the kernel does, where this section says where.
- [The ABI](../abi/README.md): the syscalls, errors and capabilities as published numbers and layouts.
- [Architectures](../architectures/README.md): x86_64, and what the preview architectures do and do not do.