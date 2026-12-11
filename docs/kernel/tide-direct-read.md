# The direct reads of Tide: model weights from the drive by DMA (B2, design)

Status: part of the Tide engine, landing stage by stage with its tests. Built: the
bounds rule, the lend rule and the lend (a write-only surface import kind),
the read of the NVMe driver at a lent IOVA, the client of the kernel for it, and the
call `MkDataImportRead` (`MDIR`), and the direct reader of engine.tide with its
block digests. Booted under QEMU (source ee75c6810, TCG, 4 vCPU, 4096M,
the data disk on NVMe with `--lane data=nvme --lane iommu=intel`, the
IOMMU enforcing): the kernel granted the lend, the drive wrote all of
the 5,027,783,488 bytes of Qwen3-8B through the read surface, engine.tide
checked them against the SHA-256 of the catalogue, and the gate opened the
model on a machine with 3,529 MiB, streamed, with no copy on the volume. Direct reads cover models laid
on the disk as plaintext plan imports (release sticks, development data
disks); a model fetched into the encrypted volume is read through
`MkDataRead`, since its bytes must be decrypted. That is the whole scope of B2:
the engine ABI (`abi/engine.toml`) defines no sealed or encrypted model
format, so every model import is plaintext and checked by its digests.

## Why

engine.tide reads a model that does not fit memory a unit at a time while
the waves run (`tide::Parts` over `MkDataRead`). Every byte goes the long
way: the NVMe driver capsule moves it into its own DMA buffer, the kernel
copies it into an IPC reply, decrypts it out of the data volume, and copies
it again into the buffer of the engine. For a model read once per wave, those
copies and the decryption are the cost of the wave.

The weights need neither. A model file laid on the disk is a plaintext
*import*: an extent the disk plan names (`src/fs/blockfs_volume/plan_types.rs`),
whose digest comes from the signed set (`tide_engine::catalogue`), never
from the disk. Public weights gain nothing from the encryption of the volume,
and their integrity comes from their digest.

## The path

1. **Verify once.** Each open of a model reads its imports whole through
   the path below and hashes them (SHA-256 against the catalogue), keeping
   a BLAKE3 digest of every 1 MiB block (`userland/capsule_tide/src/direct`).
   A file on the disk that is not its catalogue is not read directly;
   engine.tide reads the verified copy on the volume instead.
2. **Read by block.** A later read covers the whole blocks its range
   touches, at most the 4 MiB read surface, which the drive writes; each
   block is checked against its BLAKE3 before a byte of it is copied to
   the wave. The disk is not trusted between reads; a changed byte fails
   the read, and the wave that needed it fails as a read fails today
   (`IoError::Device`).
3. **The kernel part.** A new call, `MkDataImportRead(handle,
   import_bytes, offset, len)` (FileSystem), names the one import of the plan, of
   that length and the attached surface of the caller, checks the range against
   the import extent and the surface (the bounds rule below), and lends
   the surface **write-only** to the driver of the drive through the broker
   existing IOMMU path: an import into
   the domain of the device at one IOVA run, as `MkDmaImportSurface` lends a
   surface to a display, bounded by the ceiling of the block class (1024 pages
   a call). It asks the driver of the drive to read the sectors to that IOVA,
   waits, and takes the import out with the IOTLB invalidation waited on.
   The driver never maps the frames of the engine; it sees an IOVA the
   kernel lent for this one request. The IOVA run goes back to the
   the domain of the driver only after a read the driver answered: after one that
   failed, timed out or came back garbled the command may still be queued
   on the drive. Such a lend, and one the exit drains of the reader while its
   read is still queued, is parked: it stays mapped, so a late write lands
   where it was aimed and never on an unmapped page, and its frames leave
   the allocator for good. The driver serves one request at a time and
   answers each only once the command under it has completed or been
   aborted, so its answer to any request sent after the park ends the read;
   only then does the lend leave the domain and its run go back. A driver
   that lets the drive go takes its parked lends out unanswered, their runs
   held until it restarts. Parked lends count against the driver ceiling
   of held pages, so a driver that never answers again is lent nothing more.
4. **No IOMMU, no lending.** With no remapping unit confining the drive
   the call answers `ENODEV` and lends nothing; engine.tide then reads
   through `MkDataRead`, the path that exists. There is no physical-address
   fallback.

## The bounds rule

One pure function decides a request before anything is pinned or lent:
the range lies inside the extent of the import with no overflow, whole sectors
are read from the first sector the range touches, the bytes skipped at the
head and the tail fit the buffer, the buffer lies in one mapping the caller
holds, and the run is within the ceiling of the class. It is extracted to Lean
with the lend rule (`verification/extraction/lean/ImportRead`) and proved
on the extracted code in
`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean`:
every sector the drive reads holds a byte of the import and its number does
not wrap, every byte it writes lies in the caller buffer and the pages
lent, which are within the ceiling, and a lend is made only to a confined
drive of an attached surface of one to 1024 pages; on Lean standard
axioms alone. It is also held by an exhaustive host test over small
extents, offsets, lengths and buffers, as
`src/security/local_build/rules.rs` is.

## The lend rule

A second pure function decides which of the caller pages the kernel may
lend the drive (`src/hardware/broker/dma/import/lend_rule.rs`): a driver
holds the drive and a remapping unit confines it, or nothing is lent; then
every page of the buffer is mapped for the caller now, writable, not
executable, out of every broker window and DMA grant, and named once, and
the run is at most the ceiling of the class. The device writes the frames and
never reads them. It is held exhaustively by `kernel_proofs::block_lend`
(every run of up to four pages over every mix of the page bits).

The lent frames must stay allocated while the drive writes them, though
the threads of the caller may unmap the buffer meanwhile. So the buffer is
not any page of those of the caller: it is a surface engine.tide holds attached,
4 MiB, the ceiling of the class. The surface registry already keeps a surface
frames allocated while an import of it is recorded, and every path that
drops the attach (a release, the exit of the holder) takes the import out
first, with an unmap the unit does not confirm quarantining the frames;
a lend whose read is unanswered is parked instead, as above.
The lend is a second import kind beside scanout: write only, recorded for
one call, to the drive the kernel names rather than a device the caller
claims. A unit larger than the surface is read through it a slice at a
time and copied once into the buffer of the unit: one copy in place of the current
two, the IPC reply and the decryption of the volume.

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
3. The IOVA of the NVMe driver read, under the NVMe of QEMU with the IOMMU on.
4. engine.tide on direct reads: the same tokens and receipts as through
   `MkDataRead`, a changed byte on the disk refused by the digest of its unit,
   and the bytes the copies no longer move. Speeds wait for hardware.
