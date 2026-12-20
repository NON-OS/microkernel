# capsule_driver_buslogic: contracts, authority and privacy

What `capsule_driver_buslogic` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_buslogic](../README.md).

## Microkernel contract

- `MkDeviceList` finds the first MultiMaster function with its four
  register ports in I/O BAR0.
- `MkDeviceClaim`; `MkPciConfigWrite` sets Bus Master and Interrupt
  Disable.
- `MkPioGrant` on BAR0: every register access is a kernel `in` or `out`.
- `MkDmaMap` once, coherent and below 4 GiB (the mailboxes and every CCB
  field are 32-bit): one mailbox pair, the CCB, the sense buffer, then a
  64 KiB buffer.
- No `MkMmioMap`, no `MkIrqBind`: the adapter interrupt is off and the
  driver polls the incoming mailbox.
- `MkIpcRecv` serves `service:4296:driver.buslogic0`; replies go to
  `endpoint.4294967358`.

## Interface contract

The block wire as `nonos_scsi_serve` serves it, the same as every SCSI
those of host driver: HEALTHCHECK 1, GEOMETRY 2 (blocks, block bytes, max transfer
65536, flags 1 removable / 2 read-only / 4 a medium in), READ 3, WRITE 4,
FLUSH 5, IDENTIFY 6 (vendor and product, serial, medium 6). Units are
numbered in scan order, by target (0 to 15, the ID of the adapter left out)
then LUN (to 7). Statuses beside the wire: -5 (the target or the
adapter failed the command, or moved less than asked), -6 (no target, or a
block past the medium), -30 (write protected or a CD drive), -110 (the
adapter did not complete the request in 30 s; it was reset and given its
mailboxes again), -123 (no disc).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`, `Pio`
(`CAPSULE_REQUIRED_CAPS = 0x198019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Mmio`, `Irq` or `Network`. CoreExec
is for the pid of the driver: its serve loop also drains its reply endpoint,
and a reply no caller took is dropped rather than answered.

```text
allowed:   the MultiMaster claim, its port window, one DMA grant
forbidden: any other device, the memory BAR, network, files
```

Only the kernel client (sender pid 0) and a sender the kernel says
holds StoreWrite reach the medium; the kernel is asked on every request.

## Privacy and persistence

The driver keeps no block beyond the request it serves. The console names
each unit address, vendor, product and size, never its serial number.
