# The kernel

Start here to see what the NONOS kernel does in ring 0, what it leaves to [capsules](../overview/glossary-boot-root-record.md#capsule) in ring 3, where each part lives in `src/`, and which page explains it.

## What ring 0 does

NONOS is a [capability](../overview/glossary-boot-root-record.md#capability) microkernel written in Rust. The kernel is the one program that runs in ring 0, and it keeps to these jobs:

- It takes over from the bootloader at `_start`, a few lines of assembly that call `kernel_entry` with a pointer to the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) structure ([`src/arch/x86_64/asm/start.S:45-52`](../../src/arch/x86_64/asm/start.S#L45-L52 "kernel_entry"), [`src/nonos_main.rs:56-101`](../../src/nonos_main.rs#L56-L101 "kernel_entry")).
- It owns physical memory, page tables and the address space of every process.
- It schedules processes and threads on every CPU.
- It verifies a capsule before it runs, then creates the process with the [capability word](../overview/glossary-boot-root-record.md#capability-word) its signed [manifest](../overview/glossary-linux-personality.md#manifest) and its spawn site allow. The spawn site is the code that asks for the capsule: its [kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) for a capsule built into the image, or the caller of `MkCapsuleLoad` for one installed later ([Processes and capsule spawn](processes-and-spawn.md#where-capsules-come-from)).
- It routes IPC messages between [inboxes](../overview/glossary-hardware-broker.md#inbox) and checks who may send to whom.
- It checks the [capability token](../overview/glossary-boot-root-record.md#capability-token) of the caller on every system call it knows.
- It hands devices to [driver capsules](../overview/glossary-dma-pool.md#driver-capsule) through the [hardware broker](../overview/glossary-hardware-broker.md#hardware-broker): claims, register windows, DMA buffers, port I/O and interrupts, each revocable.
- It reads the ACPI tables, scans PCI, and brings up the [IOMMU](../overview/glossary-hardware-broker.md#iommu) where there is one it drives.
- It keeps time, writes the kernel log, and stops the machine cleanly on a fatal error.

## What ring 0 does not do

- Device drivers run as ring 3 capsules: disks, network cards, Wi-Fi, USB, input, audio and the GPU. The kernel side of each, under `src/hardware`, is its spawn site and an IPC client. What stays in ring 0 is platform code: the PCI scan and the virtio-rng entropy probe, `virtio_rng`, in `src/drivers` (`src/drivers/mod.rs:21-31`), the [TPM](../overview/glossary-stark-proof.md#tpm) transport under `src/security/tpm`, the [serial console](../overview/glossary-rollback-index.md#serial-console) under `src/sys/serial`, and the interrupt controllers, clocks and ACPI power button under `src/arch`.
- Services run as capsules too: the network stack, the file system service, crypto, the keyring. `src/services` keeps only capability bits in `caps`, liveness state in `lifecycle` and the [endpoint](../overview/glossary-dma-pool.md#endpoint) registry ([`src/services/mod.rs:25-34`](../../src/services/mod.rs#L25-L34 "lifecycle")). The kernel is often a client of those services: the hash, cipher, HMAC, HKDF and X25519 system calls are sent on to the `crypto` capsule over IPC by `round_trip` ([`src/security/crypto_capsule/client/transport.rs:42-58`](../../src/security/crypto_capsule/client/transport.rs#L42-L58 "round_trip")). One store stays in ring 0: the encrypted [data volume](../overview/glossary-claim-epoch.md#data-volume), in `src/fs`, as [Architecture](../overview/architecture-kernel-in-ring.md#kernel-in-ring-0) says.
- The kernel does not speak the Linux system call ABI. The calls of a Linux program reach a supervising capsule, which answers them; unknown numbers from any other process get `ENOSYS` from `syscall_handler` ([`src/arch/x86_64/syscall/manager/entry.rs:59-73`](../../src/arch/x86_64/syscall/manager/entry.rs#L59-L73 "ENOSYS")).
- Only x86_64 is a release target. A build for any other architecture, aarch64 and riscv64 included, stops at `compile_error` unless it turns on the `nonos-arch-preview` feature ([`src/lib.rs:33-40`](../../src/lib.rs#L33-L40 "compile_error")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[app capsule] -->|MkIpcSend| K[kernel]
    S[service capsule] -->|MkIpcCall| K
    D[driver capsule] -->|MkDeviceClaim, MkDmaMap| K
    K -->|messages| S
    K -->|messages, device grants| D
```

An app capsule reaches a service capsule, and a service reaches a driver capsule, only through the kernel IPC. A device is held by the one driver capsule that claimed it. The pages below describe each part.

## Kernel pages

Read them in order for the whole story, from the bootloader jump to a fatal stop, or go straight to the part you need.

### Boot and memory

- [Boot handoff](boot-handoff.md): what the bootloader passes, what the kernel checks, and the order it starts in.
- [Memory and paging](memory-and-paging.md): address spaces, page tables, hardware protections and copies to and from user memory.
- [Frame allocator](frame-allocator.md): which physical memory the kernel uses and how it hands out frames.
- [Memory safety checks](memory-safety.md): the access validator, canary scan, access patterns and stack guard check.
- [User copies: typed values and the page walk](usercopy-values-and-walk.md): the `Plain` rule and the walk behind every copy.
- [Interrupts: legacy PIC, APIC front and early IDT](interrupts-pic-apic-early-idt.md) and [kernel entry helpers and module roots](kernel-entry-module-roots.md): the boot order of interrupt setup, and the boot, entry, elf, syscall, sched and log roots.
- [Architecture helpers](arch-helpers.md): the per-architecture helper calls; parts: [boot and platform](arch-boot-and-platform.md), [power and ACPI](arch-power-and-acpi.md).

### Running processes

- [Scheduler and SMP](scheduler-and-smp.md): the one shared run queue, priorities and starting every other CPU; [lock waits](smp-lock-waits.md) that never end.
- [Timers](timers.md): clocks, the scheduler tick and the time calls.
- [Futex](futex.md): sleeping until a word in user memory changes.
- [System calls](syscalls.md): the entry path, the dispatch and how many calls there are.
- [Capabilities](capabilities.md): the bits, the token and the check on every NONOS system call.
- [Object capabilities](object-capabilities.md): the capability table, endpoints and notifications of the new object model, and what is proved about them.
- [IPC](ipc.md): inboxes, endpoints, limits and who may send to whom; [record figures](ipc-latency.md) for a call and reply and the syscall gate; the [in-kernel microbenchmarks](kernel-microbench.md).
- [Processes and capsule spawn](processes-and-spawn.md): the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate), the ELF loader, exit and reaping.
- [SMP CPU descriptors](smp-cpu-descriptors.md), [the AP boot claim](smp-boot-claim.md) and [long waits](smp-long-wait-report.md): the descriptor table and bring-up stages, the word an AP races for, and the `[LOCK]` report.
- [Process accounting](process-accounting.md), [stdio routes](process-stdio-routes.md) and [stand-ins and the process record](process-absent-calls-and-record.md): per-process counters, where output and input go, and the riscv64 stand-ins.
- [Capsule mirrors](capsule-mirrors.md): how the kernel embeds a capsule image and starts it; parts: [drivers](capsule-mirrors-drivers.md), [services](capsule-mirrors-services.md), [virtio-net](capsule-mirrors-virtio-net.md); and the [capsule blobs](capsule-blobs.md) linked into the kernel.

### Devices

- [PCI and ACPI](pci-and-acpi.md): the firmware tables and the PCI scans.
- [Hardware broker](hardware-broker.md): claims, MMIO, DMA, port I/O, PCI configuration and interrupts.
- [IOMMU](iommu.md): VT-d, AMD-Vi and what DMA is confined.
- [Tide direct reads](tide-direct-read.md): model weights from the drive by DMA into engine.tide, through the IOMMU path of the broker (design).

### Crypto and security support

- [Kernel hash functions](crypto-hashes.md): SHA-256, SHA-384, SHA-512, RIPEMD-160 and the TPM SHA-1; [SHA-3 and BLAKE3](crypto-hashes-sha3-blake3.md); [HMAC and HKDF](crypto-hashes-hmac-hkdf.md).
- [Crypto exports](crypto-exports.md): the flat `crate::crypto` names, the Base64 decoder and the acceleration flags; [the crypto error type and the attestation policy record](crypto-errors-and-attest-policy.md).

### When something goes wrong

- [Logging](logging.md): the kernel log, its tags, and how to read it with or without a serial port.
- [Panic and boot stop](panic-and-boot-stop.md): what the kernel does on a fatal error and what you can do next.

## A map of src

`src/` holds 26 folders and three files on 2026-12-20. `src/lib.rs` declares every folder as a module, from `arch` to `userspace` ([`src/lib.rs:109`](../../src/lib.rs#L109 "userspace")), and `profile_guards.rs`, the refusals of the lab and development profiles, as a private one ([`src/lib.rs:45`](../../src/lib.rs#L45 "profile_guards")). `src/nonos_main.rs` holds `kernel_entry`. The file and line counts are of the `.rs` files in each folder on 2026-12-20.

| Folder | Files | Lines | What it holds |
|---|---:|---:|---|
| `src/arch` | 2248 | 121088 | Architecture code: x86_64, the aarch64 preview and a riscv64 backend that boots under QEMU as far as its unported VM layer. Syscall entry, ACPI, VT-d and AMD-Vi units, interrupt controllers, paging. |
| `src/boot` | 69 | 3515 | The handoff from the bootloader, early init order, boot stop and panic screens. |
| `src/bus` | 26 | 1433 | The first PCI scan, BAR assignment for unassigned endpoints, AER reports. |
| `src/capabilities` | 61 | 4587 | The capability list, the bit helpers and the capability token. |
| `src/crypto` | 348 | 23882 | Hashes, ciphers, signatures, post-quantum code and the random source. |
| `src/drivers` | 116 | 7182 | The full PCI scan and config access, VMD, the virtio-rng probe. |
| `src/elf` | 79 | 3064 | ELF parsing and loading, relative relocations, ASLR. |
| `src/entry` | 4 | 180 | The out of memory handler, the VGA fallback and the security status line. |
| `src/fs` | 183 | 9533 | The encrypted data volume, and the spawn entries of the vfs and ramfs capsules. |
| `src/hardware` | 1167 | 59756 | The hardware broker, and the kernel side of each driver capsule. |
| `src/interrupts` | 114 | 5658 | The IDT, APIC and PIC handling, interrupt service routines, the timer interrupt. |
| `src/ipc` | 31 | 1998 | Inboxes, the message envelope and the router. |
| `src/kernel_core` | 239 | 13874 | The boot sequence, capsule spawn and the graphics surface registry. |
| `src/log` | 21 | 1103 | The kernel log and its backends. |
| `src/memory` | 555 | 27256 | Physical and virtual memory, paging, the heap, [IOMMU domains](../overview/glossary-hardware-broker.md#iommu-domain), the boot nonce, the KASLR slide code that nothing calls, memory encryption. |
| `src/process` | 320 | 19810 | The process table, address spaces, the scheduler, exit, signals, Linux guests. |
| `src/sched` | 2 | 84 | A re-export layer over `src/process/scheduler`. |
| `src/security` | 548 | 32029 | Capsule attestation, manifest checks, the trust anchor, the boot session, the TPM transport. |
| `src/services` | 63 | 3424 | The service endpoint registry, [peer lists](../overview/glossary-peer-list.md#peer-list) and capsule liveness. |
| `src/smp` | 96 | 5281 | Starting the other CPUs, IPIs and per CPU data. |
| `src/sys` | 160 | 7962 | The serial console, IDT setup, APIC helpers, clock, diagnostics, boot benchmarks. |
| `src/syscall` | 515 | 28560 | The syscall ABI registry, the capability contract, the dispatch and the handlers. |
| `src/thought` | 11 | 508 | A running model as a kernel object: the page rule of its working memory and what it may reach ([roadmap](../roadmap/thought.md)). |
| `src/time` | 5 | 221 | Elapsed time since boot from the CPU counter. |
| `src/usercopy` | 19 | 985 | Checked copies between user and kernel memory. |
| `src/userspace` | 525 | 26084 | The kernel side of every capsule the boot spawns: embedded bytes, spawn entry and liveness. |

The note at the top of `src/userspace` states the rule for that folder: no protocol logic lives in the kernel, only what spawning a capsule needs, with the applications declared in `apps` ([`src/userspace/mod.rs:16-31`](../../src/userspace/mod.rs#L16-L31 "apps")).

## See also

- [Architecture](../overview/architecture.md): the whole system in one diagram.
- [The capsule model](../userland/README.md): what runs in ring 3.
- [Driver model](../drivers/README.md): drivers as capsules.
- [Security](../security/README.md): the boot chain and what the kernel protects.
- [ABI](../abi/README.md): the system calls, errors and capabilities as published.
- [x86_64](../architectures/x86_64.md): the release architecture.
