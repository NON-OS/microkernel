# IOMMU: Per capsule domains

Part of [IOMMU](iommu.md).

## Per capsule domains

The [hardware broker](hardware-broker.md) gives each driver capsule one domain,
which maps nothing until `MkDmaMap` grants the capsule a buffer
([`src/hardware/broker/confine/mod.rs:24-30`](../../src/hardware/broker/confine/mod.rs#L24-L30 "attach")). `attach` runs inside
`MkDeviceClaim` and decides what the device can reach; when it refuses, the
claim fails with `EPERM`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    C[MkDeviceClaim] --> R{PCI requester id}
    R -->|none, ACPI device| N[claim granted, no DMA grant ever made]
    R -->|yes| T{unit in service covers it, interrupts remapped}
    T -->|no| X
    T -->|yes| S{id held by another capsule}
    S -->|yes| X[claim refused, EPERM]
    S -->|no| A{attach_device}
    A -->|fails| X
    A -->|ok| D[device in the domain of the capsule]
```

- If `translates` says no unit in service covers the device, the claim is
  refused (`verdict` in `src/hardware/broker/confine/decide.rs`). `translates`
  decides coverage: a unit must be enforcing and its scope must hold the device
  (`src/arch/x86_64/iommu/backend/device.rs`). Only a kernel built with
  `nonos-dev-unconfined-dma`, which a release refuses, lets it through on
  physical addresses, with a serial line saying it reaches all memory.
- A claim is refused too where interrupts are not remapped, but under
  `nonos-dev-unremapped-interrupts` (`admit` in
  `src/hardware/broker/confine/interrupts.rs`).
- If a unit covers it, the device leaves the blocked domain, or its reserved
  one, and `attach_device` puts it in the capsule domain
  (`src/hardware/broker/confine/join.rs`).
- Drives behind one VMD share a requester id; one capsule may hold several of
  them, and a second capsule is refused the shared id with `GroupHeld`
  ([`src/hardware/broker/confine/shared.rs:37-42`](../../src/hardware/broker/confine/shared.rs#L37-L42 "requester"),
  [`src/hardware/broker/confine/one.rs:52-54`](../../src/hardware/broker/confine/one.rs#L52-L54 "held_elsewhere")).
- A device with no PCI requester id, such as a controller found through ACPI, is
  no bus master: `pci_address` returns nothing for it and the claim goes ahead
  with no DMA grant ever made (`src/hardware/broker/confine/table.rs`), but
  under the development opt-in.

A DMA [grant](../overview/glossary-dma-pool.md#grant) in a confined domain is mapped with
`IommuProtection::READ_WRITE` at an I/O virtual address from the
range of the capsule itself ([`src/memory/iommu/protection.rs:29-47`](../../src/memory/iommu/protection.rs#L29-L47 "READ_WRITE")). When the capsule releases
the device, `detach` puts it back to denied, not to the identity domain, and the
domain goes with the capsule last device
(`src/hardware/broker/confine/detach.rs:24-49`).

## When remapping is not in service

Every call that claims to confine a device asks first whether a unit is
translating. `require` refuses with `NotInitialized` before bring-up has
succeeded, so the kernel never writes entries into tables no hardware walks, and
never hands a device an I/O virtual address it would take as physical
(`src/arch/x86_64/iommu/backend/enforced.rs:17-36`). On an AMD-Vi machine the
calls are refused with `AmdViNotDriven` in a build without the AMD-Vi backend,
and with no IOMMU with `NoIommu`, each with a serial line from `amd_vi` or
`absent`
([`src/arch/x86_64/iommu/backend/refuse.rs:33-38`](../../src/arch/x86_64/iommu/backend/refuse.rs#L33-L38 "absent")). Every image builds the
AMD-Vi backend, since `microkernel-core` carries `nonos-iommu-amdvi`
(`Cargo.toml`).

With no unit in service at all, a boot that is not Hardened, Air-Gapped or
AgentProof stops on the refusal card unless the person consents: the card
names the reason and the DMA protection entry of the boot menu, which reads
ON in red when set (NKA-2026-030, `stops` and `wants_consent` in
`src/memory/iommu/no_iommu_refusal.rs` and `src/memory/iommu/no_iommu_rule.rs`).
Enter switches it, and so does [kernel setup](../boot/kernel-setup.md). The
loader keeps it in its settings record, a firmware variable readable and
writable only while boot services run and sealed where there is a TPM, and
hands it over as the `DMA_CONSENT` handoff flag
(`nonos-bootloader/src/setup/early.rs`,
`src/boot/handoff/types/constants.rs`). Nothing a running system does can set
it. A development emulation loader (`dev-qemu`, never sealed for release)
gives it itself and says so on the splash; every other loader, `standard-qemu`
included, takes it from the person alone. With it, an image that carries
`nonos-dma-unconfined-posture` (the standard, qemu and dev profiles) takes the
no-IOMMU posture, and only as an allowlist: one storage controller and one
display controller may be claimed unconfined, one slot each, each of which may
reach all of memory, and every other bus-master claim is refused with its
reason (`src/hardware/broker/confine/unconfined_rule.rs`). The first storage
controller claimed takes its slot, but after a start from a disk the slot is
kept for the controller of that disk, which the loader names in the DMA record
(`src/hardware/broker/confine/boot_disk_rule.rs`): an empty SATA controller, or
one with a data disk, no longer keeps the NVMe disk of the system out. The
kernel reads the class of that device from its configuration space itself. If
the device is no storage controller, or is gone, no storage controller goes
unconfined and the refusal of each claim says which it was. A network or USB
start names none, and the first controller claimed takes the slot as before.
The boot prints
`[IOMMU] posture=dma-allowlist` with the reason and `consent=1` (`decide` in
`src/memory/iommu/no_iommu.rs`). Without it the boot prints
`[IOMMU] posture=refused` and stops, as a Hardened or Air-Gapped boot does. A
boot under QEMU with no IOMMU shows the posture line and `device DMA not
confined by hardware` on the splash
(`docs/release-evidence/0.9.3/gpu-no-iommu-1/`).

Under the posture or the development opt-in the device then reaches all of memory, and the
kernel counts it instead of hiding it. Each DMA grant made without a confining domain adds one to the count
through `note_unconfined`, and its release takes one off
([`src/memory/iommu/unconfined.rs:49-59`](../../src/memory/iommu/unconfined.rs#L49-L59 "note_unconfined")).
