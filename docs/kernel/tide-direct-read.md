# Tide direct reads: model weights from the drive by DMA (B2, design)

Status: part of the Tide engine, landing stage by stage with its tests. Built: the
bounds rule, the lend rule and the lend (a write-only surface import kind),
the NVMe driver read at a lent IOVA, the kernel client for it, and the
call `MkDataImportRead` (`MDIR`), and the direct reader of engine.tide with its
block digests. Booted under QEMU (source ee75c6810, TCG, 4 vCPU, 4096M,
the data disk on NVMe with `--lane data=nvme --lane iommu=intel`, the
IOMMU enforcing): the kernel granted the lend, the drive wrote all of
the 5,027,783,488 bytes of Qwen3-8B through the read surface, engine.tide
checked them against the catalogue SHA-256, and the gate opened the
model on a machine with 3,529 MiB, streamed, with no copy on the volume. Direct reads cover models laid
on the disk as plaintext plan imports (release sticks, development data
disks); a model fetched into the encrypted volume is read through
`MkDataRead`, since its bytes must be decrypted. That is the whole scope of B2:
the engine ABI (`abi/engine.toml`) defines no sealed or encrypted model
format, so every model import is plaintext and checked by its digests.

## Parts

- [Why, the path, and the bounds rule](tide-direct-read-path.md)
- [The lend rule, what it changes, and the stages and gates](tide-direct-read-lend.md)
