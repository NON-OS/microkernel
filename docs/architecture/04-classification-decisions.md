# Classification: decisions by area

The subtrees in each class, with the reason for each decision.

## Decisions by area

### Stays in ring 0 (K)

| Area | Why it cannot leave |
|---|---|
| `arch/x86_64`: `asm`, `syscall`, `context`, `gdt`, `cpu`, `boot`, `interrupt`, `iommu`, `paging`, `pat`, `port`, `mmio_order`, `idle`, `diag`; `arch/paging`, `arch/trap`, `arch/interrupt_controller`, `arch/user_access` | Privileged instructions and the isolation state of the hardware (rule 1) |
| `arch/x86_64/acpi/hw` | PM1 sleep, reset and power-off are port writes that end every address space at once; the ACPI service asks for them through a power capability |
| `memory/paging`, `phys`, `frame_alloc`, `buddy_alloc`, `heap`, `layout`, `kaslr`, `mmio`, `iommu`, `encryption`, `addr`, `unified`, `proof`, `dma/coherency` | Page tables, frame ownership and the memory of the kernel itself (rules 1 and 4) |
| `process` core, scheduler (without its dead policy registry), exit, userspace, context, caps, accounting, `address_space/lifecycle` | Threads, address spaces, scheduling (rules 1 and 3) |
| `smp`, `interrupts`, `sys/apic`, `sys/serial`, `sys/idt`, `sys/timer`, `sys/sync/irq_mutex`, `sys/boot_log`, `time`, `log`, `entry` | CPU bring-up, interrupt entry, the locks of the kernel itself and console |
| `capabilities` types, bits and token | The capability check (rule 2); the representation changes to object capabilities |
| `ipc/nonos_inbox`, `ipc/kernel_ipc`, `ipc/nonos_channel` (compiled part) | IPC (rule 3); the representation changes to endpoints |
| `syscall` abi, caps, contract, numbers, types, validation, dispatch router, and the mechanism handlers in `syscall/microkernel` (IPC, memory, futex, device broker, IRQ, MMIO, DMA, PCI config, capability, kill, wait, process, time, debug) | The trap path and the check (rules 1 and 2); the handler set shrinks to the surface of [08-target-syscall-surface.md](08-target-syscall-surface.md) |
| `hardware/broker`: `confine`, `dma`, `irq` (x86_64), `mmio`, `pci`, `table`, `grant`, `holder`, `device`, `reserved`, `legacy`, `bootfb`, `pci_index` and the root files other than the scope tables | Device authority is enforced by IOMMU domains, interrupt routing and page tables (rule 1); [10-target-device-authority.md](10-target-device-authority.md) gives the reduced form |
| `drivers/pci` | Config-space transport, MSI and MSI-X programming and VMD bring-up are needed by the IOMMU and IRQ code above |
| `boot` (handoff, main, panic, stop, entry marker), `kernel_core/init`, `kernel_core/process_spawn` stacks | Boot (rule 4) |
| `security/hardening` (spectre mitigations, speculation barriers, secure zeroing), `observability`, `boot_session`, `image_ceiling`, `security/crypto/random*`; `crypto/util/rng`, `entropy`, `constant_time`, `crypto/random_api`, `crypto/core` | CPU state on every entry and exit; the boot nonce; the ceiling as a monotone bound the kernel enforces itself ([migration/spawn-gate.md](migration/spawn-gate.md)); the randomness of the kernel itself for KASLR and ASLR |
| `usercopy` | The kernel only path into user memory |

### Stays in reduced form (R)

| Area | phys today | What stays | What leaves, and where |
|---|---:|---|---|
| `arch/x86_64/acpi` parser and tables, `arch/acpi_capsule*`, `hardware/broker/acpi`, `acpi_gpio`, `acpi_i2c`, `described`, `syscall/microkernel/acpi` | 18,488 | A fixed-table reader for what the kernel needs before any user thread runs: MADT (CPUs and interrupt controllers), MCFG (config space), DMAR and IVRS (IOMMU units), FADT reset and PM1 registers, HPET | Everything else to **acpi**: SRAT, SLIT, HMAT, SMBIOS, LPIT, the device description, OperationRegion policy, power-button, thermal and battery policy |
| `arch/x86_64/time` | 5,272 | TSC calibration and the timer the scheduler uses | RTC civil time to **libc** through the clock page; the dead PIT and HPET init paths deleted |
| `kernel_core/surface_registry`, `syscall/dispatch/router/surface_handlers` | 5,221 | Nothing of its own: frame sharing becomes the generic shared-memory object of [07-target-object-model.md](07-target-object-model.md) | Surfaces, rights, fences, vsync and the input ring to **display** and **input** |
| `process/foreign` | 4,842 | Delivery of a thread unknown system call or fault to an endpoint, register read and write on a thread capability, mapping into an address space one holds a capability on | The Linux-specific parts (the seal, guest naming, row reads for windows) become userland or generic operations; [migration/signal-delivery.md](migration/signal-delivery.md) |
| `hardware/broker/claim` | 3,592 | The claim record, its epoch, and revocation on holder exit: bus master off, IOMMU detach, IRQ mask | Hold rules, scope check, reset, restore, wipe and scanout takeover sequencing to **devmgr** |
| `kernel_core/process_spawn/capsule_spawn` | 2,765 | Recording the measurement the kernel computed over the frames it mapped; enforcing the ceiling on the capability set a new process receives | Certificate, manifest and attestation checks to **verifier**; ELF loading to **loader**; spawn sequencing to **init** |
| `arch/x86_64/idt`, `bus` | 2,618 | One IDT (the live one is `src/interrupts/idt`); one PCI enumerator | The duplicate IDT deleted; BAR assignment and AER reporting to **devmgr** |
| `arch/x86_64/hypervisor`, `arch/hv_backdoor.rs`, `syscall/microkernel/hv_backdoor.rs` | 2,280 | Hypercall page and SynIC MSR setup | The VMware backdoor becomes a port-range capability held by the driver that needs it |
| `process/signal` | 2,057 | Terminating a process on a fault or a kill, with an exit code | Handler frames, sigaction storage and sigreturn deleted ([migration/signal-delivery.md](migration/signal-delivery.md)) |
| `memory/hardening`, `memory/mmu` protection bits | 2,193 | Guard-page checks on kernel faults; CR0, CR4 and EFER protection bits | Dead module-protection and mapping code deleted |
| `sys/clock` | 941 | The clock-page writer | Civil time and formatting to **libc** |
| `security/attest_registry` | 637 | The per-process measurement table the kernel writes at map time | The report built from it to **attest** |
| `security/zerostate` | 529 | The RAM wipe on shutdown and panic | Volume keep and leave rules to **volume** |
| `arch/hv_vmbus.rs`, `syscall/microkernel/hv_vmbus.rs` | 514 | SynIC message and event pages | Channel policy to the VMBus driver |

### Moves to userland (U)

| Destination | phys | From |
|---|---:|---|
| init | 37,627 | `userspace/` (init, 69 capsule mirrors, tool capsules), the 64 driver `*_capsule` mirrors less their clients, `fs/vfs_capsule` and `fs/ramfs_capsule` spawn and embed, `security/*_capsule` spawn and embed, the market client, `services/lifecycle`, spawn-instance, tool-run, app-launch, prove-job and Linux-run-net system calls |
| verifier | 14,884 | Spawn-time verification in `security/`, the verification crypto (Ed25519, P-256, ML-DSA-65, hashes, bigint, HMAC, PQClean support) and its boot self-test (`crypto/application/certification`, run from `src/kernel_core/init/entry/microkernel_init.rs:58`), `MkCapsuleVerify`, `MkLocalSign`, `MkLocalVerify`, local consent, dev and local root enrolment, `MkAttestPolicy` |
| volume | 11,729 | `fs/blockfs_volume`, `fs/blockfs`, `fs/cryptoblock`, ChaCha20-Poly1305, Argon2, the keyring client, `MkData*`, `MkUserObj*` |
| storage | 7,357 | `hardware/block_device`, the nvme, ahci, virtio_blk and usb_msc clients, `MkStoreRead`, `MkStoreWrite` |
| tpm | 6,155 | `security/tpm`, `MkDeviceSecret`, `MkEnroll`, `MkBootSlots` (and `CryptoMachineKey`, which moves with the crypto system calls) |
| loader | 4,155 | `elf/loader`, `elf/types`, `elf/errors`, `elf/aslr` |
| acpi | 3,851 | `arch/x86_64/acpi/aml`, `arch/x86_64/acpi/devices`, `arch/acpi_devices.rs`, battery |
| devmgr | 2,606 | `hardware/inventory`, `hardware/boot_census`, the broker scope tables and census |
| attest | 2,013 | `security/attest_doc`, `security/capsule_measure`, `security/boot` (the verdict and boot slots), the attestation system calls |
| names | 1,481 | `services/registry`, `services/caps` |
| linux (via init) | 1,438 | `userspace/capsule_linux`: roles, tickets and terminal hand-off become the spawn plan of init for the personality |
| procmgr | 945 | Process statistics, capability listings, log tail, terminal table, process stdout and stdin |
| settings, installer, display, input, platform | 1,778 | `sys/policy`; install sources and app install; the framebuffer blit; the input operations; the hypervisor report |

### Deleted (D)

| Group | phys | Why |
|---|---:|---|
| Dead today (no live caller) | 63,816 | Listed below |
| Inert today (reached, with no effect) | 766 | `src/context`, whose getter is called on every user copy and always returns `None` because no setter is ever called ([`src/usercopy/walk/root.rs:28`](../../src/usercopy/walk/root.rs#L28 "page_table_root"), src/context/current.rs:95 (deleted), src/context/current.rs:106 (deleted)); and the per-process descriptor table in `process/fd_table.rs`, `process_fd_table.rs` and `fd_types.rs`, which every PCB carries (`src/process/core/pcb.rs:107`) and only the dead src/fs/api.rs (deleted) reads |
| Never compiled | 382 | `ipc/nonos_channel/bus.rs`, `channel.rs`, `stats.rs` are not declared in their `mod.rs` |
| Crypto system-call proxy | 1,094 | `syscall/dispatch/crypto`: a capsule that wants a hash or an AEAD calls the crypto capsule directly |
| Clients whose callers are deleted | 1,009 | The crypto and entropy capsule clients, used only by the proxy above |

The dead code, by grep, at `551bbd34`:

- **arch**: `x86_64/uefi`, `multiboot`, `smm`, `pci`, `serial`, `vga`, `watchdog`, `x86_64/api.rs`, `nonos_boot.rs` (11,755).
- **elf**: everything outside the live load path: `libmgr`, `got`, `symbol`, `hash`, `dynlink`, `reloc`, `embedded`, `cache`, `init`, `fini`, `interpreter`, `tls`, `auxv`, `stack`, `process`, `minimal` (7,304). They are deleted, and the proof bindings that point at them are rebound to the live relocator ([migration/elf-loading.md](migration/elf-loading.md), step 1).
- **fs**: the never-mounted VFS, ramfs, cryptofs, procfs (its load average moves to procmgr), fd tables, cache, path, pipe, storage, utils, the vfs and ramfs clients (12,709).
- **crypto**: P-384, RSA, Curve25519, Kyber, NTRU, Classic McEliece, SPHINCS+, the unvetted set, AES, AES-GCM, `application` apart from its self-test, base64, hardware acceleration stubs (8,405).
- **memory**: `boot_memory`, `region`, `safety`, `secure_memory`, `page_allocator` (whose only live function, `init`, calls `buddy_alloc::init`), `page_info`, the DMA allocator (7,828).
- **security**: `policy`, `quantum`, `monitoring`, most of `security/crypto`, `hardening/memory_encryption`, `boot/secure_boot`, `boot/firmware.rs`, `kernel_attest.rs`, `module_db.rs`, `periodic.rs` (4,969).
- **hardware and drivers**: the eight unused driver clients and protocols (e1000, xhci, hda, ps2_kbd, rtl8139, rtl8169, virtio_net, virtio_rng) (3,936) and `drivers/security` (879).
- **capabilities**: `audit`, `chain`, `delegation`, `multisig`, `resource`, `roles` (2,406).
- **process**: the third page-table walker in `address_space` and the Linux-style scheduling registry (1,357).
- **sys, ipc, kernel_core, boot, userspace**: `SeqLock`, `Semaphore`, `IrqRwLock`, `sys/gdt`, `ipc/pipe`, `boundary.rs`, `service.rs`, `spawn.rs`, `boot/init.rs`, `boot/vga`, the usb_hid client (2,268).

Each deletion is checked by building every profile after it ([13-migration-plan.md](13-migration-plan.md), phase 0).
