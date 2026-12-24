# IOMMU: Tests

Part of [IOMMU](iommu.md).

## Tests

The [proof crate](../overview/glossary-peer-list.md#proof-crate) `userland/kernel_proofs`
compiles from the kernel sources, by path, the DMAR scope parser
([`userland/kernel_proofs/src/dmar_scope/mod.rs:21-73`](../../userland/kernel_proofs/src/dmar_scope/mod.rs#L21-L73 "path")), the IVRS walk and
the AMD-Vi control and extended feature registers
([`userland/kernel_proofs/src/firmware_iommu/mod.rs:25-32`](../../userland/kernel_proofs/src/firmware_iommu/mod.rs#L25-L32 "path")), and the
confinement posture with its no-IOMMU rule
([`userland/kernel_proofs/src/confine_posture/mod.rs:22-36`](../../userland/kernel_proofs/src/confine_posture/mod.rs#L22-L36 "path")).
The whole crate passed, 3535 tests, on the host on 2026-12-21.
`userland/mechanism_proofs` compiles the VT-d capability registers, the
second level page table entry and the context entry encodings
([`userland/mechanism_proofs/src/iommu/mod.rs:19-31`](../../userland/mechanism_proofs/src/iommu/mod.rs#L19-L31 "path")); it passed 79 tests, with 1 ignored,
on 2026-12-21.

## See also

- [Hardware broker](hardware-broker.md): claims and DMA grants.
- [PCI and ACPI](pci-and-acpi.md): the DMAR and IVRS tables and the PCI scan.
- [Platform drivers](../drivers/platform.md): VT-d and AMD-Vi from the driver
  section.
- [Protections and limits](../security/protections-and-limits.md): what DMA
  protection does and does not cover.
- [Threat model](../overview/threat-model.md): DMA attacks in context.
