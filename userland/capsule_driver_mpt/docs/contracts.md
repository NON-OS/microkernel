# capsule_driver_mpt: the contracts

This page gives the microkernel contract of the driver, the interface it offers, and the authority it holds.

## Microkernel contract

- `MkDeviceList` finds the first 53C1030 or SAS1068 function and the first
  memory BAR that holds its system interface (BAR1 on every one of these).
- `MkDeviceClaim`; `MkPciConfigWrite` sets Memory Space, Bus Master and
  Interrupt Disable.
- `MkMmioMap` of the register window.
- `MkDmaMap` once, coherent and below 4 GiB (frames, reply frames and the
  sense buffer are named with a zero high half): the request frame, eight
  128-byte reply frames, the sense buffer, then a 64 KiB buffer.
- No `MkIrqBind`: every interrupt is masked and the driver polls the reply
  FIFO.
- `MkIpcRecv` serves `service:4298:driver.mpt0`; replies go to
  `endpoint.4294967359`.

## Interface contract

The block wire as `nonos_scsi_serve` serves it, the same as every SCSI
those of host driver: HEALTHCHECK 1, GEOMETRY 2 (blocks, block bytes, max transfer
65536, flags 1 removable / 2 read-only / 4 a medium in), READ 3, WRITE 4,
FLUSH 5, IDENTIFY 6 (vendor and product, serial, medium 6). Units are
numbered in scan order, by target (as many as the facts of the IOC give) then
LUN (to 7). Statuses beside the wire: -5 (the target or the IOC
failed the command, or moved less than asked), -6 (no target, or a block
past the medium), -30 (write protected or a CD drive), -110 (the IOC did
not complete the request in 30 s; it was reset and brought up again), -123
(no disc).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0xB8019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Pio`, `Irq` or `Network`. CoreExec
is for the pid of the driver: its serve loop also drains its reply endpoint,
and a reply no caller took is dropped rather than answered.

```text
allowed:   the IOC claim, its register window, one DMA grant
forbidden: any other device, the I/O and diagnostic BARs, events, config
           pages, firmware, network, files
```

Only the kernel client (sender pid 0) and a sender the kernel says
holds StoreWrite reach the medium; the kernel is asked on every request.
