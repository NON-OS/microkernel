# Current state: crypto, userspace, syscall, fs, elf, kernel_core and smaller modules

The rest of `src/`, module by module, measured the same way.

## crypto (23,749 phys)

The verification of the kernel needs Ed25519 and ML-DSA-65 ([`src/crypto/mod.rs:23-30`](../../src/crypto/mod.rs#L23-L30 "application")), P-256 for the signed boot-root record, SHA-2 for TPM banks and BLAKE3 (the external `blake3` crate for measurement, the in-tree one for capability-token material). The data volume needs ChaCha20-Poly1305 and Argon2. Hashing, AEAD, HMAC, HKDF and X25519 requested by capsules are forwarded to the userland crypto capsule; only Keccak-256, the random source and the machine key are computed in ring 0 for a caller. P-384, RSA, Curve25519, Kyber, NTRU, Classic McEliece, SPHINCS+, AES and AES-GCM have no live caller; with the unused parts of `application` they are 8,405 phys lines.

| Subtree | phys | Status |
|---|---:|---|
| asymmetric | 6,798 | Ed25519 and P-256 live; P-384, RSA, Curve25519 dead |
| util | 5,996 | RNG, entropy and constant-time live in ring 0; bigint and HMAC live for verification; Argon2 for the volume |
| pqc | 3,988 | ML-DSA-65 verify live; the rest dead |
| hash | 2,313 | Live |
| symmetric | 1,830 | ChaCha20-Poly1305 live for the volume; AES dead |
| application | 1,091 | A self-test at init, a vault and a signing helper; dead apart from the self-test |

## userspace (22,452 phys)

| Subtree | phys | What it does | Callers |
|---|---:|---|---|
| init | 7,459 | Init, in ring 0: `spawn_plan` (4,125) orders 17 driver stages with a compile-time topological sort and spawns capsules from 131 call sites; `supervisor` (436) restarts 32 watched services ([`src/userspace/init/supervisor/watch_rule.rs:28`](../../src/userspace/init/supervisor/watch_rule.rs#L28 "WATCHED")); `linux_jobs` (1,054) runs install, uninstall and run jobs for the Linux personality and queries the market capsule as a kernel IPC client; `instance_spawn` (703) opens extra windows | [`src/userspace/init/mod.rs:23`](../../src/userspace/init/mod.rs#L23 "instance_spawn"), and syscalls that enqueue work for it |
| 69 `capsule_*` dirs | 13,872 | Per capsule: embedded ELF, certificate, manifest and trailer (for example [`src/userspace/capsule_linux/embed.rs:22`](../../src/userspace/capsule_linux/embed.rs#L22 "LINUX_ELF")), a spawn spec, a liveness cell | The spawn plan of init |
| capsule_linux | 1,438 | The roles of the personality (`src/userspace/capsule_linux/roles.rs`), its network roles (src/userspace/capsule_linux/run_net.rs:29-36 (deleted)), terminal tickets, and direct reaches into the process table | Syscalls, process exit, init |
| tool_capsules | 679 | A registry of tool capsules run by `MkToolRun` | `src/syscall/microkernel/tool_run.rs` |

## syscall (22,331 phys)

| Subtree | phys | What it does |
|---|---:|---|
| microkernel | 15,317 | The handlers of 169 `Mk*` system calls: IPC (3,170), ACPI (1,748), the data volume (988), memory, futex, device broker, foreign process, attestation and TPM, install and launch, process statistics, terminals |
| dispatch | 3,749 | The router ([`src/syscall/dispatch/router/dispatch_fn.rs:26`](../../src/syscall/dispatch/router/dispatch_fn.rs#L26 "dispatch_syscall")), the crypto proxy (1,094), surface and input handlers, the in-ring-0 framebuffer blit for `MkSurfacePresent` |
| contract | 1,474 | The single capability gate and the per-token syscall allowlist |
| abi, caps, numbers, types, validation | 1,723 | The FourCC number registry, capability checks, argument types |

## fs (21,927 phys)

The in-kernel filesystem is never mounted. `fs::init` (src/fs/ops.rs:25 (deleted)) initialises the VFS, cryptofs, ramfs and procfs, and `FileSystemManager::init` (src/fs/manager.rs:48-60 (deleted)) also initialises the VFS; neither `fs::init` nor `init_filesystem_manager` has a caller in `src/`, so `get_vfs` always returns `None` (src/fs/vfs/vfs_global.rs:33-35 (deleted)). Files are served by the userland `capsule_vfs`.

| Subtree | phys | Status |
|---|---:|---|
| blockfs_volume | 4,112 | Live: the machine encrypted data volume behind the `MkData*` and `MkUserObj*` system calls, keyed from the TPM machine key or an Argon2 passphrase key |
| blockfs | 3,391 | Live: the on-disk format under the volume |
| cryptoblock | 1,131 | Live: AEAD per sector, I/O to the block-driver capsule over IPC |
| procfs | 1,949 | Only the load-average computation is live (`src/interrupts/timer/clock.rs:50`) |
| vfs, ramfs, cryptofs, fd, utils, cache, path, pipe, storage, loose files | 9,862 | Dead |
| vfs_capsule, ramfs_capsule | 1,481 | Embed and spawn of the two userland capsules; their kernel-side clients and protocol code (968) have no caller |

## elf (11,459 phys)

One function loads every capsule: `load_elf_entry_into`, called once, from [`src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs:34`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L34 "load_elf_entry_into"). It parses the header, maps each `PT_LOAD`, applies `R_X86_64_RELATIVE` relocations through the direct map ([`src/elf/loader/core/relocate.rs:54-125`](../../src/elf/loader/core/relocate.rs#L54-L125 "apply_relative_relocations")), drops write on `PT_GNU_RELRO` ([`src/elf/loader/core/relro.rs:33-59`](../../src/elf/loader/core/relro.rs#L33-L59 "PT_GNU_RELRO")) and computes the entry ([`src/elf/loader/core/entry.rs:34`](../../src/elf/loader/core/entry.rs#L34 "entry_point")). That path, with the types, errors and ASLR it uses, is about 3,160 phys lines; `src/elf/loader` also holds about 990 lines reached only from `load_elf_executable` and `load_elf_executable_into` (src/elf/loader/global.rs:48-64, deleted), which nothing outside `src/elf` calls, and the classification counts those 4,155 lines together as the loader that moves. The other 7,304 (`libmgr`, `got`, `symbol`, `hash`, `dynlink`, `reloc`, `embedded`, `cache`, `init`, `fini`, `interpreter`, `tls`, `auxv`, `stack`, `process`, `minimal`) have no caller outside `src/elf`. [migration/elf-loading.md](migration/elf-loading.md) covers both.

## kernel_core (10,127 phys)

| Subtree | phys | What it does | Status |
|---|---:|---|---|
| surface_registry | 4,637 | A kernel table of 256 shared framebuffer surfaces: owner frames pinned and mapped into receivers' address spaces, share rights, fences, vsync, a 1,024-entry input event ring, Linux-guest window pins | Live |
| process_spawn | 3,152 | The capsule spawn gate (`capsule_spawn`, 2,765) and kernel and user stack allocation | Live |
| init | 2,095 | Boot-time bring-up (entry, framebuffer, memory, platform) | Live |
| boundary.rs, service.rs, spawn.rs | 216 | An older component registry | Dead |

## Smaller modules

| Module | phys | What it does | Privileged operation | Callers |
|---|---:|---|---|---|
| drivers | 8,075 | `drivers/pci` (7,155) is the live PCI core: ECAM and legacy config access, enumeration (`src/kernel_core/init/platform/hardware_broker.rs:24`), Intel VMD bring-up, MSI and MSI-X programming. `drivers/security` (879) is dead | config space, MMIO | Broker |
| sys | 7,587 | Serial console, boot log, APIC init (a second APIC layer beside `arch/x86_64/interrupt`), clock page and civil time, uptime, hostname and timezone policy, benchmarks, an `IrqMutex`; `SeqLock`, `Semaphore`, `IrqRwLock` and `sys/gdt` are dead | APIC, port I/O | Everywhere |
| smp | 5,274 | AP bring-up through a trampoline, per-CPU data, IPIs and TLB shootdown, spin watchdogs | CR3, MSRs, IPIs | [`src/sys/sync/seqlock/state.rs:32`](../../src/sys/sync/seqlock/state.rs#L32 "SeqLock") |
| interrupts | 5,236 | The live IDT, exception and IRQ handlers, the timer tick | `lidt`, EOI | `src/boot/main/core_init/cpu_tables.rs:48` |
| capabilities | 3,733 | The 44-bit capability enum and the per-process token with its keyed-BLAKE3 MAC (`src/capabilities/token/material.rs:45`). `audit`, `chain`, `delegation`, `multisig`, `resource` and `roles` (2,406) are dead | none | Token mint [`src/process/caps/mint.rs:38`](../../src/process/caps/mint.rs#L38 "mint") |
| boot | 3,720 | Validation and queries of the bootloader handoff (2,303), the boot sequence, panic | none | Boot |
| services | 2,770 | An in-kernel name service: up to 256 named endpoints with a port, an owner pid and the capability bits a sender needs ([`src/services/registry.rs:68`](../../src/services/registry.rs#L68 "register_endpoint"), [`src/services/registry.rs:86`](../../src/services/registry.rs#L86 "lookup_service")); kernel-side capsule supervision and a kernel-as-client RPC transport (`lifecycle`, 1,289) | none | Spawn, IPC, 38 lookup sites |
| ipc | 2,291 | Per-process named inboxes of byte messages ([`src/ipc/nonos_channel/message.rs:29`](../../src/ipc/nonos_channel/message.rs#L29 "IpcMessage")); `pipe/` (398) duplicates `fs/pipe`; three files in `nonos_channel` are not declared in its `mod.rs` and are never compiled | none | IPC system calls ([`src/ipc/mod.rs:25`](../../src/ipc/mod.rs#L25 "nonos_channel")) |
| bus | 1,181 | A second PCI enumerator with BAR and bridge-window assignment and AER reporting | config space through `drivers/pci` | [`src/ipc/mod.rs:25`](../../src/ipc/mod.rs#L25 "nonos_channel"), [`src/ipc/mod.rs:25`](../../src/ipc/mod.rs#L25 "nonos_channel") |
| log, usercopy, context, time, entry, sched | 2,765 | Logging; `copy_from_user`/`copy_to_user` by a software page walk and the direct map ([`src/usercopy/direct.rs:37`](../../src/usercopy/direct.rs#L37 "copy_to_user_directmap")); a per-CPU context tag whose setters nothing calls, so [`src/usercopy/copy.rs:34`](../../src/usercopy/copy.rs#L34 "copy_to_user") always falls back to the active CR3; `now_ns`; OOM handling ([`src/usercopy/copy.rs:34`](../../src/usercopy/copy.rs#L34 "copy_to_user")); re-exports of `process::scheduler` | none beyond the direct map | Everywhere |
