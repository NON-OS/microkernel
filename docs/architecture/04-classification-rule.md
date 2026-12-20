# Classification: the rule and the destination services

How a subtree is given its class, and the userland services that receive what moves.

## The rule

A piece of code stays in ring 0 only if at least one of these holds:

1. **It executes a privileged instruction or writes state the CPU or an IOMMU trusts for isolation**: page tables, CR3, the IDT, GDT and TSS, MSRs, the local and I/O APIC, IOMMU tables and registers, the `SYSCALL` and interrupt entry paths.
2. **It is the capability check itself**: the code that decides whether a caller holds the authority for an operation on a kernel object.
3. **It must be atomic with respect to scheduling**: the context switch, the IPC rendezvous that moves a message and a reply capability between threads, the choice of the scheduler.
4. **It must run before any user thread can**: early memory, the first address space and the start of the first user task.

Nothing else qualifies, however trusted it is. A component can stay in the TCB and still leave ring 0; [05-trusted-computing-base.md](05-trusted-computing-base.md) treats that separately. Parsing untrusted bytes (ELF images, ACPI tables, manifests, certificates, attestation trailers, TCG logs) never qualifies on its own: the parse can run in an address space that holds only the authority its answer needs.

## The destination services

These are the userland components that receive what leaves ring 0. Their trust and its bounds are in [05-trusted-computing-base.md](05-trusted-computing-base.md); the capabilities named here are the object capabilities of [07-target-object-model.md](07-target-object-model.md).

| Service | Receives | Holds | New kernel interface it needs |
|---|---|---|---|
| **init** (root task) | `src/userspace/init` (spawn plan, supervisor, Linux jobs), every `embed.rs` and `spawn.rs` (as a boot package of images, certificates, manifests and trailers), `services/lifecycle`, `tool_capsules`, app launch and instance spawn, prover jobs | Every capability the kernel creates at boot: untyped memory, the ASID pool, IRQ control, the device root, the TPM window, the boot package frames | The object model itself: address-space, thread, endpoint, frame and untyped capabilities; a boot-info page that describes them |
| **loader** | The live ELF path (`elf/loader`, `elf/types`, `elf/errors`, `elf/aslr`) | During one spawn: the new address space capability and the frames of the image; afterwards nothing | `MapFrame` into a target address space, `ProtectRange`, `ThreadWriteRegisters` (see [migration/elf-loading.md](migration/elf-loading.md)) |
| **verifier** | Certificate, manifest and attestation verification (`security/capsule_manifest`, `nonos_id_cert`, `nonos_trust_anchor`, `capsule_attest`, `admission_cache`, `dev_roots`, `local_build`, `attest_policy`), the verification crypto, `MkCapsuleVerify`, `MkLocalVerify`, `MkLocalSign`, enrolment of dev and local roots | Read access to frames it is handed; a badged endpoint on which it answers; for local signing, a key derived through the TPM service | None beyond IPC with capability transfer; the kernel trusts its answer through the mechanism of [migration/spawn-gate.md](migration/spawn-gate.md) |
| **devmgr** (device manager) | Claim admission rules, scope tables, reset, restore and wipe sequencing (`hardware/broker/claim` in part, `scope*.rs`, `census`), `hardware/inventory`, `hardware/boot_census`, PCI enumeration and BAR assignment (`bus/pci`, part of `drivers/pci`) | The device root: per-device config-window, device-frame, IOMMU-domain and IRQ capabilities, which it hands to drivers | Device, IOMMU-domain and IRQ objects (see [10-target-device-authority.md](10-target-device-authority.md)) |
| **acpi** (the existing ACPI capsule) | Table parsing (`arch/x86_64/acpi` except PM1 and reset), the resource extractor (`aml`), ACPI device description, the grant and policy rules of `hardware/broker/acpi`, battery and thermal policy, `MkAcpi*` | Firmware-table frames, OperationRegion windows as frame and port-range capabilities, a power endpoint | Port-range capabilities in place of per-access port I/O system calls |
| **tpm** | The TPM driver and command builders (`security/tpm`), the boot verdict (`security/boot`), the attestation document, PCR 14 capsule events, the machine key, the device secret, enrolment | The TPM window as a device-frame capability, from devmgr | None |
| **attest** | The running-capsule registry as a report, `MkAttestDoc`, `MkAttestEntries`, `MkBootAttest` | A read capability on the kernel measurement table; an endpoint to tpm | A read-only measurement table per process (see [09-target-spawn-and-boot-trust.md](09-target-spawn-and-boot-trust.md)) |
| **volume** | The encrypted data volume (`fs/blockfs_volume`, `fs/blockfs`, `fs/cryptoblock`), `MkData*`, `MkUserObj*`, its AEAD and Argon2, the keyring client, zerostate volume rules | An endpoint to storage, an endpoint to tpm, an endpoint to the keyring capsule | None |
| **storage** | The block layer (`hardware/block_device`), its clients for nvme, ahci, virtio_blk and usb_msc, raw store sectors (`MkStoreRead`, `MkStoreWrite`) | Endpoints to the block-driver capsules | None |
| **names** | The service registry (`services/registry`, `services/caps`), `MkServiceLookup`, `MkServiceRegister` | One endpoint capability per registered service, received from init | Capability transfer over IPC |
| **procmgr** | Process statistics, capability listings, log tail, terminal table, process stdout and stdin, private writes | A read capability on the kernel process-information page; endpoints to terminals | A read-only process-information page |
| **display** | The surface registry policy, fences, vsync and the input ring (`kernel_core/surface_registry`), the framebuffer blit, `MkSurface*`, `MkInput*` | The boot framebuffer as a device-frame capability; memory objects shared with clients | Shared memory objects (frames mapped into several address spaces) |
| **installer** (the existing `capsule_installer`) | Install sources, app install and uninstall | An endpoint to verifier, to volume and to storage | None |
| **settings** | Hostname, timezone and policy push (`sys/policy`) | An endpoint | None |
| **linux** (the existing personality) | The personality roles and terminal tickets (`src/userspace/capsule_linux`) move to init; the personality keeps its userland | Per guest: its address-space and thread capabilities; per connection, a narrow network capability ([12-target-network-authority.md](12-target-network-authority.md)) | Fault and syscall delivery to an endpoint, already present as the foreign mechanism |
