# Current state: arch, hardware, memory, process and security

What each of these five modules holds, what it needs from ring 0, and who calls it.

## arch (112,764 phys)

`src/arch/mod.rs` gates the trees: `aarch64` (29,301) on `target_arch = "aarch64"` ([`src/arch/mod.rs:18-19`](../../src/arch/mod.rs#L18-L19 "aarch64")), `fdt` (6,352) on aarch64 or riscv64 ([`src/arch/mod.rs:18-19`](../../src/arch/mod.rs#L18-L19 "aarch64")), `riscv64` (8,545) on riscv64 ([`src/arch/mod.rs:60-61`](../../src/arch/mod.rs#L60-L61 "riscv64")). The x86_64 tree is glob re-exported ([`src/arch/mod.rs:60`](../../src/arch/mod.rs#L60 "riscv64")), so `crate::arch::foo` can name `x86_64::foo`.

| Subtree | phys | What it does | Privileged operation | Callers / status |
|---|---:|---|---|---|
| x86_64/acpi | 14,203 | Parses RSDP, XSDT, FADT, MADT, MCFG, HPET, SRAT, SLIT, DMAR and other tables from firmware memory; `aml/` (2,071) is a bounded resource extractor that scans DSDT bytes for `_HID`/`_CRS` without executing AML; `hw/` (1,336) does PM1 sleep, reset and power-button port I/O | Port I/O for PM1 and reset; reads of physical firmware memory | `src/boot/main/core_init/acpi_tables.rs:29`; parsing untrusted firmware data is most of the tree |
| x86_64/iommu | 10,937 | VT-d and AMD-Vi DMA remapping and interrupt remapping, translation tables, ACS | IOMMU MMIO registers, IOMMU page tables | `src/kernel_core/init/entry/init_dma_protection.rs:51`; fault polling from the timer, `src/interrupts/timer/clock.rs:54` |
| x86_64/time | 5,272 | TSC calibration, PIT, CMOS RTC, HPET | `rdtsc`, PIT and RTC port I/O, HPET MMIO | `src/boot/main/core_init/init_core_systems.rs:30`; `x86_64::time::init` is reached only from dead `x86_64/api.rs` |
| x86_64/interrupt | 4,723 | LAPIC and x2APIC, IOAPIC routing including remapped routes, legacy PIC masking, the brokered-IRQ ISR stubs | APIC MSRs and MMIO, PIC port I/O | `src/arch/init_broker_irq_routing.rs`, boot sequence |
| x86_64/uefi | 3,392 | UEFI runtime services, variables, secure boot | none exercised | Dead: nothing outside the directory names `uefi::` |
| x86_64/cpu | 2,936 | CPUID features, hybrid core kind, frequency calibration | `cpuid`, MSRs | Scheduler and logging |
| x86_64/multiboot | 2,884 | Multiboot2 information parser | none | Dead: only caller is src/arch/nonos_boot.rs:30 (deleted), inside `init_early`, which nothing calls |
| x86_64/hypervisor | 2,184 | CPUID hypervisor classification, the VMware backdoor (port 0x5658), Hyper-V SynIC and hypercalls for VMBus | `in eax,dx` on the backdoor port, SynIC MSRs, `vmcall` | [`src/syscall/microkernel/hv_backdoor.rs:26`](../../src/syscall/microkernel/hv_backdoor.rs#L26 "sys_hv_backdoor") passes userland requests through |
| x86_64/boot | 2,064 | MSR and CPUID wrappers, SSE and AVX enable | MSRs, control registers | AP bring-up, extended state init |
| x86_64/smm | 1,630 | SMM detection and management | MSRs | Dead: nothing outside the directory names `smm::` |
| x86_64/gdt | 1,522 | GDT, TSS, IST stacks | `lgdt`, `ltr`, MSRs | Boot and AP bring-up; the TSS has I/O-bitmap support ([`src/arch/x86_64/gdt/tss_struct.rs:40`](../../src/arch/x86_64/gdt/tss_struct.rs#L40 "iomap_base")) that nothing uses |
| x86_64/pci | 1,518 | A third PCI enumerator | config space | Dead: only caller is src/arch/nonos_boot.rs (deleted) |
| x86_64/idt | 1,437 | A second IDT implementation | `lidt` | Its `init` is reached only from dead code; the live IDT is `src/interrupts/idt` |
| x86_64/port | 1,445 | `in`/`out` wrappers | port I/O | ACPI hardware code |
| x86_64/serial | 1,145 | 16550 driver | port I/O | Dead: the live console is `sys::serial` over `arch::console` |
| x86_64/vga, watchdog, smaller | 1,094 | Text-mode VGA, TCO watchdog | port I/O | Dead apart from the `Color` type |
| x86_64 asm, syscall, context, paging, pat, diag | 2,598 | SYSCALL entry and exit, context switch, CR3, PAT | the instructions themselves | Every path |
| paging (arch-neutral) | 1,132 | CR3 read and write, `invlpg`, PCID | CR3, TLB | Address-space switch |
| trap, interrupt_controller | 1,539 | Arch-neutral facades over the IDT, GIC and PLIC | none of their own | Exception and IRQ paths |

## hardware (55,041 phys)

| Subtree | phys | What it does | Privileged operation | Callers / status |
|---|---:|---|---|---|
| broker | 29,348 | The device broker: device table, claims, IOMMU confinement, DMA, MMIO, IRQ, port I/O and PCI-config grants to userland drivers, plus the ACPI capsule grants | See below | 27 device syscalls and about 30 ACPI syscalls |
| broker/acpi | 6,172 | Grant and policy layer for the userland ACPI capsule: which tables it may read, which OperationRegion windows its interpreter may reach, sleep and S5, power button ownership, NUMA, thermal and PCI hot-unplug stores. About 400 lines touch registers; the rest are rules and stores | Port I/O and config space, through about 400 lines | `src/syscall/microkernel/acpi/` |
| broker/irq | 4,513 | Vector slots, INTx, MSI and MSI-X binding, interrupt remapping, the ISR dispatch (1,624 of it is aarch64 and riscv64) | IOAPIC, MSI, MSI-X and IR programming, EOI | [`src/arch/x86_64/interrupt/broker/isr/gate.rs:35`](../../src/arch/x86_64/interrupt/broker/isr/gate.rs#L35 "on_vector") |
| broker/claim | 3,592 | The claim state machine: firmware check, hold rules, scope check against the services the holder serves, bus master off, D0, reset, BAR restore, takeover, admit; release and exit; wipe between holders ([`src/hardware/broker/claim/claim.rs:26`](../../src/hardware/broker/claim/claim.rs#L26 "claim")) | PCI config writes (Command, PM, FLR) | `MkDeviceClaim`, process exit |
| broker/confine | 3,237 | One IOMMU domain per holder (`src/hardware/broker/confine/capsule.rs:46`), ACS and isolation-group checks, IOVA allocation, RMRR | IOMMU domain programming | Claim and DMA paths |
| broker/dma | 3,235 | Kernel-allocated zeroed buffers mapped into both the address space of the caller and the IOMMU domain of the holder; surface import for GPUs | page tables, IOMMU tables | `MkDmaMap`, surface pinning |
| broker/mmio, pci, pio | 3,328 | BAR mapping into the caller (`src/hardware/broker/mmio/map_install.rs:39`); allow-listed config reads and writes; port I/O, where every single `in` or `out` is a system call run in ring 0 (`src/hardware/broker/pio/access/raw/in16.rs:24`) | page tables, config space, port I/O | Device syscalls |
| block_device | 4,673 | The kernel block layer: boot and store disk choice, GPT and MBR, store copy and mirror, volume-scope rules, the SCSI wire protocol for eight driver capsules. No register access; every I/O is IPC to a userland driver | none | Store syscalls, the data volume (`src/syscall/microkernel/data/read.rs:58`), zerostate |
| inventory | 1,453 | Classifies broker records into hardware families by ID tables | none | The spawn plan of init |
| boot_census | 589 | Builds the `[CENSUS]` lines | none | Init, `MkBootCensus` |
| 64 `*_capsule` dirs | 18,907 | Per driver capsule: `embed.rs` (3,547 lines) bakes the driver ELF, certificate, manifest and trailer into the kernel; `spawn.rs` (4,015) builds the spawn spec; 11 dirs also hold a kernel-side IPC client in `client/` (5,175 lines, with `protocol/` 1,264), and usb_msc_capsule holds one in loose files. No ring-0 driver code: none contains a register access | none | Spawned from the spawn plan of init. Only four clients have a kernel caller, all in `block_device`: nvme, ahci, virtio_blk and usb_msc. The other eight clients (e1000, xhci, hda, ps2_kbd, rtl8139, rtl8169, virtio_net, virtio_rng) are dead |

## memory (30,306 phys)

The live initialisation is `unified::init_unified_vm` ([`src/kernel_core/init/entry/init_vm_and_protection.rs:27`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L27 "init_unified_vm")). A second entry, `unified::init_all_memory_subsystems`, has no caller.

| Subtree | phys | What it does | Privileged operation | Status |
|---|---:|---|---|---|
| paging | 6,766 | The page-table manager: address spaces, map and unmap in an ASID, `translate_in_asid` ([`src/memory/paging/manager/api/mapping_in_asid.rs:75`](../../src/memory/paging/manager/api/mapping_in_asid.rs#L75 "unmap_page_in_asid")), TLB shootdown (1,062 lines), faults | page tables, CR3, `invlpg`, IPIs | Live, authoritative |
| phys | 1,676 | The real physical frame allocator: bitmap, quarantine, KASLR-seeded start | none itself | Live |
| frame_alloc | 595 | Facade over `phys` | none | Live |
| buddy_alloc | 1,230 | Kernel virtual ranges and guarded kernel stacks, backed by `frame_alloc` | page tables | Live |
| mmu | 1,602 | CR0.WP, CR4 SMEP, SMAP and UMIP, EFER.NX; a `mapping/` subtree that duplicates `paging` | control registers | Protection bits live; mapper dead |
| mmio, heap, layout, iommu front end, kaslr, encryption, proof, unified, addr | 8,993 | Kernel MMIO mappings, the global allocator, address-space layout constants, IOMMU posture, KASLR, SME/TME, MMIO-map audit records | page tables, MSRs | Live |
| boot_memory, region, safety, secure_memory, page_allocator, page_info, dma | 8,047 | A second boot allocator, a region manager, integrity checks, the `secure_memory` allocator, a page allocator API, a page tracker and a DMA allocator | none exercised | Dead apart from `page_allocator::init`, the `PageFlags` type and the `dma::coherency` trait |

## process (19,572 phys)

| Subtree | phys | What it does | Privileged operation | Status |
|---|---:|---|---|---|
| foreign | 4,842 | The Linux-guest mechanism: an empty, capability-free guest process supervised by its creator; unknown syscall numbers parked and handed to the supervisor ([`src/process/foreign/trap.rs:28`](../../src/process/foreign/trap.rs#L28 "redirect")); peer map, copy, protect, pin and TLS on the guest address space; fork, exec and threads for guests; register-context read and write for signal delivery (`src/process/foreign/signal_call.rs`); the seal that records what a guest ran | page tables, user frames through the direct map | Live, x86_64 only; the personality in userland drives it |
| scheduler | 4,320 | Five fixed priority bands with round robin inside a band ([`src/process/scheduler/selection/band_scan.rs:53`](../../src/process/scheduler/selection/band_scan.rs#L53 "band_of")), directed yield, tick preemption, kernel realtime and deadline task queues. `policy.rs` and `policy_types.rs` (407) implement a Linux-style SCHED_FIFO, RR and DEADLINE registry that selection never reads | context switch, CR3, timer | Live apart from the policy registry |
| core | 2,300 | PCB, process table, TIDs, thread groups, argv, VMAs, FPU state | none itself | Live |
| signal | 2,057 | Signal state, sigaction storage, an in-kernel handler-frame builder and sigreturn | user stack writes | The handler path is unreachable: nothing calls `SignalState::set_action` and no syscall installs a handler ([migration/signal-delivery.md](migration/signal-delivery.md)) |
| address_space | 1,225 | `lifecycle/` (242) creates and releases address spaces through `memory::paging` ([`src/process/address_space/lifecycle/setup.rs:27`](../../src/process/address_space/lifecycle/setup.rs#L27 "create_address_space"), [`src/process/address_space/lifecycle/release.rs:56`](../../src/process/address_space/lifecycle/release.rs#L56 "cleanup_address_space_keeping")); `fork.rs`, `ops.rs`, `pcid.rs`, `tlb.rs`, `protection.rs` are a third, unused page-table walker | page tables | lifecycle live; the rest dead |
| exit, userspace, context, caps, accounting, small files | 4,592 | Teardown and reclaim, ring-3 entry and return, CPU context, the per-process capability token, accounting; `operations_exec.rs` holds `enumerate_all_processes`, which the shutdown wipe uses ([`src/security/hardening/memory_sanitization/kernel_stacks.rs:37`](../../src/security/hardening/memory_sanitization/kernel_stacks.rs#L37 "enumerate_all_processes")); `fd_table.rs`, `process_fd_table.rs` and `fd_types.rs` define a descriptor table every PCB carries ([`src/process/operations_exec.rs:24`](../../src/process/operations_exec.rs#L24 "enumerate_all_processes")) and only the dead src/fs/api.rs (deleted) reads | `sysret`, `iretq` | Live, apart from the descriptor table, which is inert |

## security (24,340 phys)

| Subtree | phys | What it does | Privileged operation | Status / callers |
|---|---:|---|---|---|
| tpm | 5,674 | A TPM 2.0 driver (FIFO/TIS and CRB) and fixed command builders: PCR read and extend, NV read of the rollback floor ([`src/security/tpm/boot_reads/floor.rs:66-72`](../../src/security/tpm/boot_reads/floor.rs#L66-L72 "rollback_floor")), quote, an AK, a PCR-policy-bound HMAC machine key, a release-policy-approved device secret, EK and AK enrolment | MMIO of the TPM window | Boot verdict, PCR 14 extend on every capsule admission, the data volume key, and five system calls (`CryptoMachineKey`, `MkDeviceSecret`, `MkEnroll`, `MkAttestDoc`, `MkBootSlots`) |
| hardening | 2,697 | Spectre mitigations (IBPB, IBRS, STIBP, SSBD, RSB fill, L1D flush, MDS clear), speculation barriers on entry and exit, secure zeroing; `memory_encryption/` (338) is dead | MSRs, `verw`, cache flush | Context switch, syscall entry and exit |
| crypto | 1,723 | Fallback random source; constant-time helpers, key management, trusted keys and hashes with no live caller | none | Mostly dead |
| boot | 1,377 | `loader_check` (379), the verdict of the kernel itself on the bootloader, run once ([`src/security/boot/loader_check/run.rs:28`](../../src/security/boot/loader_check/run.rs#L28 "check_bootloader")): replay of the TCG log against PCR 4 and the rollback floor through `nonos_boot_measure`; `slots`, the boot-slot record; `secure_boot` (612) is dead | TPM reads | [`src/security/boot/mod.rs:21`](../../src/security/boot/mod.rs#L21 "loader_check"); a refusal halts the boot ([`src/kernel_core/init/entry/loader_refusal.rs:31`](../../src/kernel_core/init/entry/loader_refusal.rs#L31 "refuse_unchecked_loader")) |
| capsule_manifest, nonos_id_cert, nonos_trust_anchor, capsule_attest, admission_cache, dev_roots, local_build, attest_policy | 4,029 | the verifiers of the spawn gate: identity certificate, publisher-signed manifest, the v4 attestation trailer (Merkle path plus STARK through `nox_verify`), the vendor root and enrolled roots, the keyed-tag trailers of locally built capsules, and an acceptance cache | none | Spawn path, `MkCapsuleVerify`, `MkLocalVerify`, `MkLocalSign` |
| crypto_capsule, entropy_capsule, keyring_capsule, market_capsule | 3,659 | Embed and spawn of four userland capsules, plus kernel-side IPC clients: the crypto client serves the crypto system calls by forwarding them, the keyring client serves the data volume, the market client serves init Linux jobs | none | See [11-target-services-out-of-kernel.md](11-target-services-out-of-kernel.md) |
| attest_registry, attest_doc, capsule_measure | 1,693 | The table of running capsules with what was proved about each; the TPM-quoted "what is running" document; the PCR 14 capsule event log | TPM | Spawn path, `MkAttestDoc` |
| policy, quantum, monitoring, loose dead files | 2,378 | Canary and CFI configuration, user sessions, a post-quantum "engine", a rootkit scanner, kernel self-attestation | none | Dead |
| zerostate, observability, boot_session, image_ceiling | 970 | Shutdown and panic wipe and the only route to power-off; address redaction in fault output; the boot nonce in capability tokens; the image capability ceiling | power control | Live |
