# Driver broker ABI: calls

This page covers the calls a driver capsule makes to the broker.

## 1. Calls

Arguments in register order, `a0` upward. A call returns a non-negative value
on success and a negative errno on failure.

```
MkDeviceList(class: u32, buf: *mut DeviceRecord, count: u64) -> count written
MkDeviceClaim(device_id: u64) -> claim epoch
MkDeviceRelease(device_id: u64) -> 0

MkMmioMap(device_id: u64, claim_epoch: u64, bar_and_flags: u64,
          offset: u64, length: u64, out: *mut MmioMapOut) -> 0
MkMmioUnmap(grant_id: u64) -> 0

MkIrqBind(device_id: u64, claim_epoch: u64, irq_source: u32, flags: u32,
          vector_count: u32, out: *mut IrqBindOut) -> 0
MkIrqUnbind(grant_id: u64) -> 0
MkIrqAck(grant_id: u64) -> 0
MkIrqPoll(grant_id: u64, out: *mut IrqPollOut) -> 0
MkIrqWait(grant_id: u64, last_seq: u64, timeout_ms: u64, out_seq: *mut u64) -> 0 or 1

MkDmaMap(device_id: u64, claim_epoch: u64, length: u64, flags: u32,
         out: *mut DmaMapOut) -> 0
MkDmaUnmap(grant_id: u64) -> 0
MkDmaImportSurface(device_id: u64, claim_epoch: u64, handle: u64,
                   out: *mut DmaImportOut) -> 0
MkDmaUnimportSurface(import_id: u64) -> 0

MkPciConfigRead(device_id: u64, claim_epoch: u64, offset: u32, width: u32) -> value
MkPciConfigWrite(device_id: u64, claim_epoch: u64, offset: u32, value: u16) -> 0

MkPioGrant(device_id: u64, claim_epoch: u64, bar_index: u8, flags: u32,
           out: *mut PioGrantOut) -> 0
MkPioRead(grant_id: u64, port_offset: u16, width: u8, out: *mut u32) -> 0
MkPioWrite(grant_id: u64, port_offset: u16, width: u8, value: u32) -> 0
MkPioRelease(grant_id: u64) -> 0
```

`MkDeviceList` with `count == 0` returns the number of matching devices and
writes nothing; `class == 0` lists every device, and a class no device has
gives an empty list. `MkMmioMap` packs `bar_and_flags = (bar_index << 32) |
flags` (`src/syscall/microkernel/dispatch/unpack.rs`). `MkIrqWait` with
`grant_id == 0` waits on every grant the caller holds; it writes the
sequence to pass as the next `last_seq`, may return early on any wake, and
returns 1 when it slept its whole timeout with the sequence unmoved.

Output records, `repr(C)`, little-endian:

```
MmioMapOut  { u64 user_va; u64 length; u64 grant_id; }                    24 bytes
IrqBindOut  { u64 grant_id; u64 vector; }                                 16 bytes
IrqPollOut  { u64 seq; u64 overflow; }                                    16 bytes
DmaMapOut   { u64 user_va; u64 device_addr; u64 length; u64 grant_id; }   32 bytes
DmaImportOut { u64 device_addr; u64 length; u64 import_id; }              24 bytes
PioGrantOut { u16 port_base; u16 port_count; u32 _pad; u64 grant_id; }    16 bytes
```
