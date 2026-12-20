# Tide direct reads: the lend rule and the stages

This page covers the lend rule, what the design changes and who else it touches, and the stages and gates.

## The lend rule

A second pure function decides which pages of the caller the kernel may
lend the drive (`src/hardware/broker/dma/import/lend_rule.rs`): a driver
holds the drive and a remapping unit confines it, or nothing is lent; then
every page of the buffer is mapped for the caller now, writable, not
executable, out of every broker window and DMA grant, and named once, and
the run is at most the ceiling of the class. The device writes the frames and
never reads them. It is held exhaustively by `kernel_proofs::block_lend`
(every run of up to four pages over every mix of the page bits).

The lent frames must stay allocated while the drive writes them, though
threads of the caller itself may unmap the buffer meanwhile. So the buffer is
not any page of the caller: it is a surface engine.tide holds attached,
4 MiB, the ceiling of the class. The surface registry already keeps the
frames of a surface allocated while an import of it is recorded, and every path that
drops the attach (a release, the exit of the holder) takes the import out
first, with an unmap the unit does not confirm quarantining the frames;
a lend whose read is unanswered is parked instead, as in [the path](tide-direct-read-path.md#the-path).
The lend is a second import kind beside scanout: write only, recorded for
one call, to the drive the kernel names rather than a device the caller
claims. A unit larger than the surface is read through it a slice at a
time and copied once into the buffer of the unit: one copy in place of the
two of today, the IPC reply and the decryption of the volume.

## What it changes, and who else it touches

| Where | Change | Overlap |
|---|---|---|
| `src/hardware/broker/dma/import/` | an import kind the device writes, lent for one call | the formal model `scanout_import_read_only` splits into a read-only scanout import and a write-only, call-bounded block import, in `formal/` |
| `src/syscall/` | the new call, its capability row, the generated syscall and capability tables regenerated in the same commit | the extraction (`verification/extraction`) |
| `src/hardware/block_device/` | a read whose destination is an IOVA | |
| `userland/capsule_driver_nvme` | a read to a kernel-lent IOVA, PRPs built from it | NKA-2026-111 (its reply path): the change stays out of the reply path, sequenced with the driver audit |
| `userland/capsule_tide` | `PartRead` over direct reads, with the per-unit digests | |

The IOMMU findings NKA-2026-030, -040 and -140 are about devices DMA can
reach without a confining domain; this path lends nothing without one.

## Stages and gates

1. The bounds rule, its exhaustive test and its Lean theorem.
2. The block import kind and the kernel call, with kernel_proofs for every
   refusal and the unimport on every exit path.
3. The NVMe driver IOVA read, under the QEMU NVMe with the IOMMU on.
4. engine.tide on direct reads: the same tokens and receipts as through
   `MkDataRead`, a changed byte on the disk refused by the digest of its unit,
   and the bytes the copies no longer move. Speeds wait for hardware.
