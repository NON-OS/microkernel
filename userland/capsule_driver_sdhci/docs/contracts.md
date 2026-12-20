# capsule_driver_sdhci: the contracts

This page gives the microkernel contract of the driver, the interface it offers, and the authority it holds.

## Microkernel contract

The capsule talks to hardware only through the broker:

- `MkDeviceList` lists PCI functions; class 08h subclass 05h are matched
  here (`userland/capsule_driver_sdhci/src/emmc/pci`), since the broker files them under OTHER.
- `MkDeviceClaim` binds one host to this process; `MkDeviceRelease` gives
  it back when its card does not come up.
- `MkPciConfigRead` reads Slot Information; `MkPciConfigWrite` sets memory
  decoding with the INTx pin off at the claim, bus mastering only once the
  host reset is seen to finish, and bus mastering off again before the
  release.
- `MkMmioMap` maps the register BAR of the slot; `MkMmioUnmap` on release.
- `MkDmaMap` maps the ADMA2 descriptor page and the data buffer every
  transfer goes through, below 4 GiB (`MK_DMA_MAP_DMA32`) on a host without
  64-bit addressing, which 32-bit ADMA2 reaches. Neither is unmapped by
  hand: `MkDeviceRelease` frees them once it reads Bus Master back off.
- `MkIpcRecv` and `MkIpcSend` serve `driver.sdhci0` on
  `service:4260:driver.sdhci0`, replying to `endpoint.4294967324`.

The kernel validates the capability token, owns address spaces and the IOMMU
domain, and tears every grant down on exit. It holds no SDHCI or MMC logic.

The driver guards the medium itself (`userland/capsule_driver_sdhci/src/server/medium.rs`, the AHCI
capsule rule): every op but the health check answers only the kernel
block client (sender pid 0) or a sender the kernel says holds `StoreWrite`,
asked with `MkCapCheck` on every request.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` (1) | server liveness | status word |
| `OP_GEOMETRY` (2) | the disk size and shape | 20-byte geometry |
| `OP_READ` (3) | read `count` blocks at `lba` | `count * 512` bytes |
| `OP_WRITE` (4) | write `count` blocks at `lba` | status word |
| `OP_FLUSH` (5) | flush the cache of the card | status word |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio` and
`Dma` (`CAPSULE_REQUIRED_CAPS = 0xb8018`). No `Irq`: completions are polled
and the INTx pin is off.

```text
allowed:   device enumeration, one device claim, slot MMIO, DMA, IPC
forbidden: IRQ, PIO, network, filesystem, admin, debug, raw kernel memory
```
