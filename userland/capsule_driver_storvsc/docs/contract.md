# capsule_driver_storvsc: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

- The VMBus core (`driver.vmbus0`) learns the SCSI controller channel
  from the offer of the host and has the kernel make it a record
  (`MkHvChannel`): vendor 0x1414, device 0x5343, on the virtual bus, the
  the relid of the channel in `irq_source`. Only `driver.storvsc0` may claim it.
- `MkDeviceList` finds that record; the driver looks for up to 15 s,
  every 100 ms, while the core brings the bus up, and leaves if none comes.
- `MkDeviceClaim` of the record.
- `MkDmaMap` once, coherent: the ring of the guest (32 pages, its header page
  first), the ring of the host (the same), then a 64 KiB buffer. A channel
  record has no requester id, so its grants carry physical addresses;
  the broker makes them under the no-IOMMU posture or the development
  opt-in, as for every guest driver.
- `MkHvPost` on the record, connection 0: GPADL_HEADER and GPADL_BODY over
  the 64 ring pages, OPENCHANNEL, and at the end CLOSECHANNEL and
  GPADL_TEARDOWN. The kernel takes only messages naming this channel and
  pages held on this record. `MkHvRecv` on the record hands back the
  the answers of the host for this channel alone. `MkHvSignal` on the record
  signals the host.
- No `MkIrqBind`: the driver polls the ring of the host.
- `MkIpcRecv` serves `service:4304:driver.storvsc0`; replies go to
  `endpoint.4294967394`.

## Interface contract

The block wire as `nonos_scsi_serve` serves it, the same as every SCSI
those of host driver: HEALTHCHECK 1, GEOMETRY 2 (blocks, block bytes, max transfer
65536 or the smaller limit of the host, flags 1 removable / 2 read-only / 4 a
medium in), READ 3, WRITE 4, FLUSH 5, IDENTIFY 6. Units are numbered in
scan order, by target (0 and 1) then LUN (0 to 254). Statuses beside the
wire: -5 (the host failed the command, or moved less than asked), -6
(no target or LUN, or a block past the medium), -30 (write protected or a
CD drive), -110 (the host did not complete the request in 30 s; the bus
was reset), -123 (no disc).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0x98019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Mmio`, `Pio`, `Irq` or `Network`.
CoreExec is for the pid of the driver: its serve loop also drains its reply
endpoint, and a reply no caller took is dropped rather than answered.

```text
allowed:   the record of the SCSI channel, its MkHv* calls, one DMA grant
forbidden: any other channel or device, the VMBus root, network, files
```

Only the kernel client (sender pid 0) and a sender the kernel says
holds StoreWrite reach the medium; the kernel is asked on every request.

## Privacy and persistence

The driver keeps no block beyond the request it serves. The console names
each unit address, vendor, product and size, never its serial number.
