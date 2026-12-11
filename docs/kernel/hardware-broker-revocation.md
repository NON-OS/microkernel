# The hardware broker: revocation, errors and tests

Part of [The hardware broker](hardware-broker.md).

## Revocation

- `MkMmioUnmap`, `MkDmaUnmap` and `MkPioRelease` take back one grant.
- `MkDeviceRelease` drops the device IRQ and PIO grants, then `release` takes the claim out and retires the device, then drops IRQ and PIO grants again, for a bind that passed its check meanwhile ([`src/syscall/microkernel/device.rs:52-62`](../../src/syscall/microkernel/device.rs#L52-L62 "sys_device_release")). The retire runs one order: Bus Master off; the grants out of their tables; the BARs unmapped from the tables the holder runs in, the included of a thread, the shootdown waited on; port accesses drained; the function reset; DMA out of the device domain, the invalidation waited on; the frames freed; the domain detached; only then the device claimable again, `EBUSY` until then (`retire` in `src/hardware/broker/claim/retire.rs:49-59`).
- On exit `teardown` releases every grant the process holds, through `release_all_for_pid` and its IRQ, DMA and PIO twins ([`src/process/exit/teardown.rs:25-29`](../../src/process/exit/teardown.rs#L25-L29 "teardown")); the MMIO release first retires each device the process holds, in the same order ([`src/hardware/broker/mmio/release.rs:47-59`](../../src/hardware/broker/mmio/release.rs#L47-L59 "release_all_for_pid"); `release_all_for_pid` in [`src/hardware/broker/claim/release.rs:50-60`](../../src/hardware/broker/claim/release.rs#L50-L60 "release")).

A DMA buffer is freed in a fixed order by `teardown` in the DMA module: unmap it from the tables its holder runs in, from any context, take it out of the device domain, scrub it, and only then return the frames ([`src/hardware/broker/dma/teardown.rs:50-67`](../../src/hardware/broker/dma/teardown.rs#L50-L67 "scrub")). If the domain will not give the buffer up, the frames are kept out of use for good rather than handed to someone else. `scrub` writes zeros through the kernel [directmap](../overview/glossary-claim-epoch.md#directmap) before the frames are reused ([`src/hardware/broker/dma/scrub.rs:30-40`](../../src/hardware/broker/dma/scrub.rs#L30-L40 "scrub")).

## Errors

| Errno | Value | When |
|---|---:|---|
| `EPERM` | -1 | No claim on the device, an IOMMU in service would not take it, a reserved line, or a mapping that would expose an MSI-X table or its pending bit array. |
| `ENOMEM` | -12 | No frames, no user address space, the grant quota of the holder spent, or no free vector. |
| `EBUSY` | -16 | The device is claimed by another process, or the line is already bound. |
| `ENODEV` | -19 | No such device, or the kernel could not program the device MSI or MSI-X. |
| `EINVAL` | -22 | A bad length, alignment, BAR index or vector count. |
| `ERANGE` | -34 | A `DMA32` buffer whose device address does not fit 32 bits. |
| `EOPNOTSUPP` | -95 | An unknown flag. |
| `ESTALE` | -116 | The claim epoch is not the live one, or the claim was released while the map was being made. |

The DMA mapping is in `errno_for` ([`src/syscall/microkernel/dma/errno.rs:24-38`](../../src/syscall/microkernel/dma/errno.rs#L24-L38 "errno_for")), the MMIO mapping beside `MmioMapError` ([`src/syscall/microkernel/mmio/errno_map.rs:27-38`](../../src/syscall/microkernel/mmio/errno_map.rs#L27-L38 "MmioMapError")) and the IRQ mapping beside `IrqBindError` ([`src/syscall/microkernel/irq/errno_map.rs:28-46`](../../src/syscall/microkernel/irq/errno_map.rs#L28-L46 "IrqBindError")). `ESTALE` and `EOPNOTSUPP` are not in the `[errors]` table of [abi/syscalls.toml](../../abi/syscalls.toml); [Errors](../abi/errors.md) has both, with the rest of the codes.

## Tests

The [proof crate](../overview/glossary-peer-list.md#proof-crate) `userland/kernel_proofs` compiles the I/O address placement (`userland/kernel_proofs/src/iova_space/mod.rs`), the confinement posture (`userland/kernel_proofs/src/confine_posture/mod.rs`), the user windows (`userland/kernel_proofs/src/device_windows/mod.rs`), the MMIO window rule (`userland/kernel_proofs/src/mmio_window/mod.rs`), the DMA pool sizing (`userland/kernel_proofs/src/dma_pool_bitmap/mod.rs`) and the PCI vendor bits (`userland/kernel_proofs/src/pci_quirk_bits/mod.rs`) from the kernel sources. It passed, 388 tests, in the flake check run on this commit.
