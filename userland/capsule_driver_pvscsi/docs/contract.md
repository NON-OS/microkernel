# capsule_driver_pvscsi: contracts and lifecycle

This page covers the microkernel contract, the interface contract,
authority, privacy and persistence, the runtime lifecycle, the failure
model, the current implemented surface, the wire format, state ownership,
and operating rules.

## Microkernel contract

- `MkDeviceList` finds the first PVSCSI function and its first memory BAR
  of at least 32 KiB (BAR1 behind an I/O BAR0 on VMware, BAR0 on QEMU).
- `MkDeviceClaim`; `MkPciConfigWrite` sets Memory Space, Bus Master and
  Interrupt Disable.
- `MkMmioMap` of the 32 KiB register window.
- `MkDmaMap` once, coherent: the rings state, the request ring and the
  completion ring a page each, a sense page, then a 64 KiB buffer.
- No `MkIrqBind`: every interrupt is masked and the driver polls the
  completion ring.
- `MkIpcRecv` serves `service:4294:driver.pvscsi0`; replies go to
  `endpoint.4294967357`.

## Interface contract

The block wire as `nonos_scsi_serve` serves it, the same as every SCSI
those of host driver: HEALTHCHECK 1, GEOMETRY 2 (blocks, block bytes, max transfer
65536, flags 1 removable / 2 read-only / 4 a medium in), READ 3, WRITE 4,
FLUSH 5, IDENTIFY 6 (vendor and product, serial, medium 6). Units are
numbered in scan order, by target (0 to 63) then LUN. Statuses beside the
wire: -5 (the target or the adapter failed the command, or moved less
than asked), -6 (no target, or a block past the medium), -30 (write
protected or a CD drive), -110 (the adapter did not complete the request in
30 s; it was reset and given fresh rings), -123 (no disc).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0xB8019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Pio`, `Irq` or `Network`. CoreExec
is for the pid of the driver: its serve loop also drains its reply endpoint,
and a reply no caller took is dropped rather than answered.

```text
allowed:   the PVSCSI claim, its register window, one DMA grant
forbidden: any other device, the I/O BAR, the message ring, network, files
```

Only the kernel client (sender pid 0) and a sender the kernel says
holds StoreWrite reach the medium; the kernel is asked on every request.

## Privacy and persistence

The driver keeps no block beyond the request it serves. The console names
each unit address, vendor, product and size, never its serial number.

## Runtime lifecycle

Claim, command bits, the register window, the DMA grant. ADAPTER_RESET,
every interrupt masked, the three ring pages zeroed, SETUP_RINGS with one
page each (32 request and 128 completion descriptors) and its status read;
the ring sizes the adapter writes into the rings state are checked against
the layout. Then targets 0 to 63: REPORT LUNS on LUN 0 (a selection timeout
costs that one request), each listed LUN up to 255 probed through
`nonos_scsi`. An adapter with nothing on it is given back and the driver
leaves.

One request at a time: the descriptor (a fresh context, the data buffer
and its length or none, the sense page, the direction, the CDB up to 16
bytes, the LUN in byte 1 of the LUN field, bus 0, the target), the request
producer moved, the read/write doorbell for a READ or WRITE and the other
for everything else, then the completion ring polled: 64 looks a yield
apart, then a millisecond between looks, up to 30 s.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last. A selection timeout ends a command as no target; a bus or
device reset, a lost bus, an aborted queue or an adapter timeout is tried
again (four sends at most, with unit attentions and BUSY status under the
same rule); any other host status fails it, as does a completion for a
context the driver did not send. A request never completed resets the
adapter and gives it fresh rings; one that does not take them is given up
on and every later request answers -5.

## Current implemented surface

- Up to 16 units: disks of 512 to 4096-byte blocks and CD/DVD drives, as
  `nonos_scsi` serves them.

## Wire format

The block wire as `nonos_scsi_serve/src/wire` defines it; the PVSCSI
request and completion descriptors and the rings state as Linux
`vmw_pvscsi.h` lays them out (`userland/capsule_driver_pvscsi/src/constants/regs.rs`).

## State ownership

The capsule owns the adapter, its rings and the buffer. The kernel block
layer owns what is read and written, and when.

## Operating rules

- One request out at a time; nothing is sent to an adapter that did not
  come back.
- Never unmask an interrupt; never use the message ring.
- Never log a serial number.
