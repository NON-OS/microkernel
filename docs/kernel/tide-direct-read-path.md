# Tide direct reads: why, the path and the bounds rule

This page covers why direct reads exist, the path a read takes, and the bounds rule.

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
from the disk. Public weights gain nothing from the volume encryption,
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
   import_bytes, offset, len)` (FileSystem), names the one import in the plan of
   that length and the attached surface of the caller, checks the range against
   the extent of the import and the surface (the bounds rule below), and lends
   the surface **write-only** to the driver of the drive through the
   existing IOMMU path of the broker: an import into
   the device domain at one IOVA run, as `MkDmaImportSurface` lends a
   surface to a display, bounded by the ceiling of the block class (1024 pages
   a call). It asks the drive driver to read the sectors to that IOVA,
   waits, and takes the import out with the IOTLB invalidation waited on.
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
not wrap, every byte it writes lies in the buffer of the caller and the pages
lent, which are within the ceiling, and a lend is made only to a confined
drive of an attached surface of one to 1024 pages; on the standard
Lean axioms alone. It is also held by an exhaustive host test over small
extents, offsets, lengths and buffers, as
`src/security/local_build/rules.rs` is.
