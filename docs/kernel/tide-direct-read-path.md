# Tide direct reads: why, the path and the bounds rule

Why direct reads exist, the path a read takes, and the bounds rule.

## Why

engine.tide reads a model that does not fit memory a unit at a time while
the waves run (`tide::Parts` over `MkDataRead`, [`userland/tide_engine/src/tide/parts.rs:38`](../../userland/tide_engine/src/tide/parts.rs#L38 "Parts")). Every byte goes the long
way: the NVMe driver capsule moves it into its own DMA buffer, the kernel
copies it into an IPC reply, decrypts it out of the data volume, and copies
it again into the buffer of the engine. For a model read once per wave, those
copies and the decryption are the cost of the wave.

The weights need neither. A model file laid on the disk is a plaintext
*import*: an extent the disk plan names ([`src/fs/blockfs_volume/plan_types.rs:22-28`](../../src/fs/blockfs_volume/plan_types.rs#L22-L28 "import")),
whose digest comes from the signed set (`tide_engine::catalogue`, [`userland/tide_engine/src/lib.rs:26`](../../userland/tide_engine/src/lib.rs#L26 "catalogue")), never
from the disk. Public weights gain nothing from the volume encryption,
and their integrity comes from their digest.

## The path

1. **Verify once.** Each open of a model reads its imports whole through
   the path below and hashes them (SHA-256 against the catalogue), keeping
   a BLAKE3 digest of every 1 MiB block ([`userland/capsule_tide/src/direct/checked.rs:65-81`](../../userland/capsule_tide/src/direct/checked.rs#L65-L81 "Sha256"), [`userland/capsule_tide/src/direct/blocks.rs:22`](../../userland/capsule_tide/src/direct/blocks.rs#L22 "BLOCK")).
   A file on the disk that is not its catalogue is not read directly;
   engine.tide reads the verified copy on the volume instead.
2. **Read by block.** A later read covers the whole blocks its range
   touches, at most the 4 MiB read surface, which the drive writes ([`userland/capsule_tide/src/direct/blocks.rs:24`](../../userland/capsule_tide/src/direct/blocks.rs#L24 "SURFACE")); each
   block is checked against its BLAKE3 before a byte of it is copied to
   the wave ([`userland/capsule_tide/src/direct/checked.rs:100`](../../userland/capsule_tide/src/direct/checked.rs#L100 "blake3")). The disk is not trusted between reads; a changed byte fails
   the read, and the wave that needed it fails as a read fails today
   (`IoError::Device`, [`userland/capsule_tide/src/stats.rs:60`](../../userland/capsule_tide/src/stats.rs#L60 "Device")).
3. **The kernel part.** A new call, `MkDataImportRead(handle,
   import_bytes, offset, len)` ([`src/syscall/microkernel/data/import_read.rs:35`](../../src/syscall/microkernel/data/import_read.rs#L35 "sys_data_import_read")), gated as `MkDataImport` is, on `StoreWrite` and the file right ([`src/syscall/contract/cap_table/mk_device.rs:52-54`](../../src/syscall/contract/cap_table/mk_device.rs#L52-L54 "MkDataImportRead")), names the one import in the plan of
   that length and the attached surface of the caller, checks the range against
   the extent of the import and the surface (the bounds rule below), and lends
   the surface **write-only** to the driver of the drive through the
   existing IOMMU path of the broker: an import into
   the device domain at one IOVA run, as `MkDmaImportSurface` lends a
   surface to a display, bounded by the ceiling of the block class (1024 pages
   a call, [`src/hardware/broker/dma/import/lend_rule.rs:34`](../../src/hardware/broker/dma/import/lend_rule.rs#L34 "LEND_PAGES_MAX")). It asks the drive driver to read the sectors to that IOVA,
   waits, and takes the import out with the IOTLB invalidation waited on ([`src/fs/blockfs_volume/direct_read.rs:56-90`](../../src/fs/blockfs_volume/direct_read.rs#L56-L90 "direct_read"), [`src/hardware/broker/dma/import/lend.rs:91`](../../src/hardware/broker/dma/import/lend.rs#L91 "IOTLB")).
   The driver never maps the frames of the engine; it sees an IOVA the
   kernel lent for this one request. The IOVA run goes back to the
   domain of the driver only after a read the driver answered: after one that
   failed, timed out or came back garbled the command may still be queued
   on the drive. Such a lend, and one the exit of the reader drains while its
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
   the call answers `ENODEV` and lends nothing ([`src/hardware/broker/dma/import/lend_rule.rs:75-80`](../../src/hardware/broker/dma/import/lend_rule.rs#L75-L80 "admit"), [`src/syscall/microkernel/data/import_read.rs:54`](../../src/syscall/microkernel/data/import_read.rs#L54 "ERRNO_NODEV")); engine.tide then reads
   through `MkDataRead`, the path that exists. There is no physical-address
   fallback.

## The bounds rule

One pure function, `plan`, decides a request before anything is pinned or lent
([`src/hardware/block_device/import_read_rule.rs:72-98`](../../src/hardware/block_device/import_read_rule.rs#L72-L98 "plan")): the range is not empty and lies inside the
extent of the import with no overflow, it starts on a sector and is whole
sectors but at the end of the file, the buffer is page aligned, the
sectors the drive writes fit the buffer, and the pages are within the
ceiling of the lend. It is extracted to Lean
with the lend rule (`verification/extraction/lean/ImportRead`) and proved
on the extracted code in
`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean`
([`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean:176`](../../verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean#L176 "every_sector_read_lies_in_the_extent"), [`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean:196`](../../verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean#L196 "every_byte_written_lies_in_the_buffer"), [`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean:208`](../../verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean#L208 "admit_ok"), [`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean:215`](../../verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean#L215 "admit_surface_ok")):
every sector the drive reads holds a byte of the import and its number does
not wrap, every byte it writes lies in the buffer of the caller and the pages
lent, which are within the ceiling, and a lend is made only to a confined
drive of an attached surface of one to 1024 pages; on the standard
Lean axioms alone ([`verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean:279-280`](../../verification/extraction/lean/NonosExtraction/ImportReadRefinement.lean#L279-L280 "axioms")). It is also held by an exhaustive host test over small
extents, offsets, lengths and buffers ([`userland/kernel_proofs/src/import_read/mod.rs:17-20`](../../userland/kernel_proofs/src/import_read/mod.rs#L17-L20 "exhaustively")).
