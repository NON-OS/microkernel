# capsule_driver_virtio_scsi: contracts and authority

What the driver needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

- `MkDeviceList` finds the first virtio-scsi function.
- `MkDeviceClaim`; `MkPciConfigWrite` sets Memory Space, Bus Master and
  Interrupt Disable.
- `MkPciConfigRead` for the capability walk (`nonos_virtio`), `MkMmioMap`
  for the common, notify and device configuration regions; a function
  without the modern capabilities is refused (no legacy transport).
- `MkDmaMap` once, coherent: the ring in the first page, the request header
  and its response in the second, a 64 KiB buffer after them.
- No `MkIrqBind`: the available ring asks for no interrupt and the driver
  polls the used ring.
- `MkIpcRecv` serves `service:4292:driver.virtio_scsi0`; replies go to
  `endpoint.4294967356`.

## Interface contract

The block wire as `nonos_scsi_serve` serves it:

| Op | Value | Request | Reply body |
|---|---|---|---|
| `HEALTHCHECK` | 1 | none | none |
| `GEOMETRY` | 2 | none | blocks u64, block bytes u32, max transfer u32, flags u32 |
| `READ` | 3 | lba u64, count u32 | count * block bytes |
| `WRITE` | 4 | lba u64, count u32, then the blocks | none |
| `FLUSH` | 5 | none | none |
| `IDENTIFY` | 6 | none | 64 bytes: vendor and product, serial, medium 6 (SCSI) |

Units are numbered in the order the scan finds them: by target, then by
LUN. The flags of GEOMETRY: 1 removable, 2 read-only, 4 a medium in; a CD drive
is asked again each time, so a disc changed is served as it is now. Every
op on a unit with no disk answers -6. Statuses beside the wire: -5
(the target or the device failed the command, or moved less than asked),
-6 (a block past the medium), -30 (write protected or a CD drive), -110
(the device did not return the request in 30 s; it was reset and brought
back), -123 (no disc in the drive).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0xB8019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Pio`, `Irq` or `Network`. CoreExec
is for the pid of the driver: its serve loop also drains its reply endpoint,
and a reply no caller took is dropped rather than answered.

```text
allowed:   the virtio-scsi claim, its three register regions, one DMA grant
forbidden: any other device, the control and event queues, network, files
```

Raw sectors hold every partition on a disk, another system files among
them, and the store the next boot trusts. Only the client of the kernel
(sender pid 0) and a sender the kernel says holds StoreWrite reach the
medium; the kernel is asked on every request. A health check stays open.

## Privacy and persistence

The driver keeps no block beyond the request it serves. The console names
each unit address, vendor, product and size, never its serial number.
