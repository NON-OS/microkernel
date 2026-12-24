# IOMMU: What the kernel does

Part of [IOMMU](iommu.md).

## What the kernel does

- With an Intel VT-d unit that the firmware described and left off, the kernel
  turns translation and interrupt remapping on at boot. Every function the PCI
  scan found starts blocked, but for one firmware reserved memory for (an
  RMRR), which keeps those ranges alone; anything the scan did not find is
  denied.
- When a [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) claims a
  device behind a unit in service, the device moves into an
  [IOMMU domain](../overview/glossary-hardware-broker.md#iommu-domain) of that capsule alone, which maps only the DMA
  buffers the capsule was granted.
- AMD-Vi units are taken back from firmware and driven the same way: every
  requester id starts blocked with its interrupts refused, and a device with
  IVMD ranges keeps those alone.
- With no unit, or a unit that did not come up, DMA is unrestricted, every PCI
  claim is refused, and the kernel says so on the [serial
  console](../overview/glossary-rollback-index.md#serial-console).

Everything here is read from the code. No hardware report for this release
covers whether a given machine units come into service; the build provides the
QEMU boot described below.

## Which IOMMU

On x86_64 the vendor is chosen from the ACPI tables, never from CPUID: a DMAR
table with at least one remapping unit means VT-d, an IVRS table without one
means AMD-Vi, and neither means none. `IommuVendor` has five values on
2026-12-20: those three, `ArmSmmuV3` and `AppleDart`
([`src/memory/iommu/vendor.rs:23-35`](../../src/memory/iommu/vendor.rs#L23-L35 "IommuVendor")). `detect` makes the x86_64 choice once; when both
tables exist VT-d wins and the AMD units are named as unconfined
(`src/arch/x86_64/iommu/backend/select.rs`).

The x86_64 backend is compiled with `nonos-arch-iommu`; every other build takes
`src/arch/iommu_backend/`
([`src/memory/iommu/backend.rs:27-32`](../../src/memory/iommu/backend.rs#L27-L32 "iommu_backend")).
On aarch64 that backend uses the SMMUv3 of the device tree when it is in
service, else the Apple DARTs when any is, else neither
([`src/arch/iommu_backend/aarch64.rs:26-36`](../../src/arch/iommu_backend/aarch64.rs#L26-L36 "select_vendor")).
On riscv64, and on x86_64 without the feature, the `absent` backend answers
that nothing translates
([`src/arch/iommu_backend/mod.rs:17-31`](../../src/arch/iommu_backend/mod.rs#L17-L31 "absent")).
With no unit in service every mapping request is refused rather than ignored,
as the note above `iommu` says ([`src/memory/mod.rs:46-49`](../../src/memory/mod.rs#L46-L49 "iommu")).
The `esp-desktop` boot cell gives QEMU an SMMUv3 and its log says the driver is
in service
([`desktop_checks.py:46`](../../scripts/aarch64_boot_checks/desktop_checks.py#L46 "iommu=smmuv3")); `nix run .#qemu` with
`--arch aarch64` gives one on every boot
([`tools/nonos_qemu/arm.py:105`](../../tools/nonos_qemu/arm.py#L105 "iommu=smmuv3"))
([aarch64 platform state](../architectures/platform-state-aarch64.md)).
