# Tide direct reads: the lend rule and the stages

The lend rule, what the design changes and who else it touches, and the stages and gates.

## The lend rule

A second pure function decides what the kernel may lend the drive
([`src/hardware/broker/dma/import/lend_rule.rs:19-27`](../../src/hardware/broker/dma/import/lend_rule.rs#L19-L27 "lend")): a driver holds the drive and a remapping unit
confines it, or nothing is lent ([`src/hardware/broker/dma/import/lend_rule.rs:75-80`](../../src/hardware/broker/dma/import/lend_rule.rs#L75-L80 "admit")); then the reader
holds the surface attached and may write it, the read wants at least one page and
at most the ceiling of the class, 1024 pages, and no more than the surface holds
([`src/hardware/broker/dma/import/lend_rule.rs:86-104`](../../src/hardware/broker/dma/import/lend_rule.rs#L86-L104 "admit_surface")). The lend carries the pages the planned read
writes and no others ([`src/hardware/broker/dma/import/lend_rule.rs:109-111`](../../src/hardware/broker/dma/import/lend_rule.rs#L109-L111 "lent_pages")). The device writes the frames and
never reads them ([`src/hardware/broker/dma/import/lend_rule.rs:30-31`](../../src/hardware/broker/dma/import/lend_rule.rs#L30-L31 "DEVICE_READS")). It is held by `kernel_proofs::block_lend`, which
compiles the rule ([`userland/kernel_proofs/src/block_lend/mod.rs:20`](../../userland/kernel_proofs/src/block_lend/mod.rs#L20 "path")) and runs every mix of attached, writable, held
and wanted pages over a set of counts ([`userland/kernel_proofs/src/block_lend/tests.rs:38-43`](../../userland/kernel_proofs/src/block_lend/tests.rs#L38-L43 "a_surface_is_lent_only_attached_writable_and_within_the_ceiling")).

The lent frames must stay allocated while the drive writes them, though
threads of the caller itself may unmap the buffer meanwhile. So the buffer is
not any page of the caller: it is a surface engine.tide holds attached,
4 MiB, the ceiling of the class ([`userland/capsule_tide/src/direct/blocks.rs:24`](../../userland/capsule_tide/src/direct/blocks.rs#L24 "SURFACE")). The surface registry already keeps the
frames of a surface allocated while an import of it is recorded, and every path that
drops the attach (a release, the exit of the holder) takes the import out
first, with an unmap the unit does not confirm quarantining the frames;
a lend whose read is unanswered is parked instead, as in [the path](tide-direct-read-path.md#the-path).
The lend is a second import kind beside scanout: write only, recorded for
one call, to the drive the kernel names rather than a device the caller
claims ([`src/hardware/broker/dma/import/lend.rs:18-22`](../../src/hardware/broker/dma/import/lend.rs#L18-L22 "write")). A unit larger than the surface is read through it a slice at a
time and copied once into the buffer of the unit: one copy in place of the
two of today, the IPC reply and the decryption of the volume.

## What it changes, and who else it touches

| Where | Change | Overlap |
|---|---|---|
| `src/hardware/broker/dma/import/` | an import kind the device writes, lent for one call ([`src/hardware/broker/dma/import/lend.rs:45-50`](../../src/hardware/broker/dma/import/lend.rs#L45-L50 "lend_surface")) | the invariant `scanout_import_read_only` holds for a scanout import, and a lend is write only and bounded by one call ([`src/hardware/broker/dma/import/mod.rs:31-41`](../../src/hardware/broker/dma/import/mod.rs#L31-L41 "scanout_import_read_only")) |
| `src/syscall/` | the new call ([`src/syscall/microkernel/data/import_read.rs:35`](../../src/syscall/microkernel/data/import_read.rs#L35 "sys_data_import_read")), its capability row ([`src/syscall/contract/cap_table/mk_device.rs:52`](../../src/syscall/contract/cap_table/mk_device.rs#L52 "MkDataImportRead")) and its registry entry ([`src/syscall/abi/registry/mk3.rs:78`](../../src/syscall/abi/registry/mk3.rs#L78 "MkDataImportRead")) | the extraction ([`verification/extraction/import_read/src/lib.rs:1`](../../verification/extraction/import_read/src/lib.rs#L1 "NONOS")) |
| `src/hardware/block_device/` | a read whose destination is an IOVA ([`src/hardware/block_device/mod.rs:63-65`](../../src/hardware/block_device/mod.rs#L63-L65 "LentRead")) | |
| `userland/capsule_driver_nvme` | a read to a kernel-lent IOVA, PRPs built from it ([`userland/capsule_driver_nvme/src/server/handlers/read_at.rs:38-48`](../../userland/capsule_driver_nvme/src/server/handlers/read_at.rs#L38-L48 "iova"), [`userland/capsule_driver_nvme/src/nvm/prp.rs:30`](../../userland/capsule_driver_nvme/src/nvm/prp.rs#L30 "build_prp_at")) | NKA-2026-111 (its reply path): the change stays out of the reply path, sequenced with the driver audit |
| `userland/capsule_tide` | `PartRead` over direct reads, with the per-unit digests ([`userland/capsule_tide/src/volume.rs:64`](../../userland/capsule_tide/src/volume.rs#L64 "PartRead"), [`userland/capsule_tide/src/direct/checked.rs:76`](../../userland/capsule_tide/src/direct/checked.rs#L76 "blake3")) | |

The IOMMU findings NKA-2026-030, -040 and -140 are about devices DMA can
reach without a confining domain; this path lends nothing without one.

## Stages and gates

1. The bounds rule, its exhaustive test and its Lean theorem ([`src/hardware/block_device/import_read_rule.rs:72`](../../src/hardware/block_device/import_read_rule.rs#L72 "plan"), [`userland/kernel_proofs/src/import_read/mod.rs:19`](../../userland/kernel_proofs/src/import_read/mod.rs#L19 "path")).
2. The block import kind and the kernel call, with kernel_proofs for every
   refusal and the unimport on every exit path ([`userland/kernel_proofs/src/block_lend/tests.rs:30`](../../userland/kernel_proofs/src/block_lend/tests.rs#L30 "nothing_is_lent_to_an_unheld_or_unconfined_drive")).
3. The NVMe driver IOVA read, under the QEMU NVMe with the IOMMU on ([`userland/capsule_driver_nvme/src/server/handlers/read_at.rs:25`](../../userland/capsule_driver_nvme/src/server/handlers/read_at.rs#L25 "handle")).
4. engine.tide on direct reads: the same tokens and receipts as through
   `MkDataRead`, a changed byte on the disk refused by the digest of its unit,
   and the bytes the copies no longer move. Speeds wait for hardware.
