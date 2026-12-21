# Tide direct reads: model weights from the drive by DMA (B2, design)

Status: part of the Tide engine, landing stage by stage with its tests. Built: the
bounds rule ([`src/hardware/block_device/import_read_rule.rs:72`](../../src/hardware/block_device/import_read_rule.rs#L72 "plan")), the lend rule ([`src/hardware/broker/dma/import/lend_rule.rs:86`](../../src/hardware/broker/dma/import/lend_rule.rs#L86 "admit_surface")) and the lend, a write-only surface import kind ([`src/hardware/broker/dma/import/lend.rs:45`](../../src/hardware/broker/dma/import/lend.rs#L45 "lend_surface")),
the NVMe driver read at a lent IOVA ([`userland/capsule_driver_nvme/src/server/handlers/read_at.rs:38-48`](../../userland/capsule_driver_nvme/src/server/handlers/read_at.rs#L38-L48 "iova")), the kernel client for it ([`src/fs/blockfs_volume/direct_read.rs:56`](../../src/fs/blockfs_volume/direct_read.rs#L56 "direct_read")), the
call `MkDataImportRead` (`MDIR`, [`src/syscall/numbers/defs.rs:80`](../../src/syscall/numbers/defs.rs#L80 "MkDataImportRead")), and the direct reader of engine.tide with its
block digests ([`userland/capsule_tide/src/direct/checked.rs:65-81`](../../userland/capsule_tide/src/direct/checked.rs#L65-L81 "Sha256")). Booted under QEMU (source ee75c6810, TCG, 4 vCPU, 4096M,
the data disk on NVMe with `--lane data=nvme --lane iommu=intel`, the
IOMMU enforcing): the kernel granted the lend, the drive wrote all of
the 5,027,783,488 bytes of Qwen3-8B through the read surface, engine.tide
checked them against the catalogue SHA-256, and the gate opened the
model on a machine with 3,529 MiB, streamed, with no copy on the volume. Direct reads cover models laid
on the disk as plaintext plan imports (release sticks, development data
disks) ([`src/fs/blockfs_volume/direct_read.rs:17-24`](../../src/fs/blockfs_volume/direct_read.rs#L17-L24 "plaintext")); a model fetched into the encrypted volume is read through
`MkDataRead` ([`src/syscall/numbers/defs.rs:79`](../../src/syscall/numbers/defs.rs#L79 "MkDataRead")), since its bytes must be decrypted. That is the whole scope of B2:
the engine ABI (`abi/engine.toml`) defines no sealed or encrypted model
format, so every model import is plaintext and checked by its digests ([`userland/tide_engine/src/catalogue.rs:70`](../../userland/tide_engine/src/catalogue.rs#L70 "sha256")).

## Parts

- [Why, the path, and the bounds rule](tide-direct-read-path.md)
- [The lend rule, what it changes, and the stages and gates](tide-direct-read-lend.md)
