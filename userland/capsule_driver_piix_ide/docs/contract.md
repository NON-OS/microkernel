# capsule_driver_piix_ide: contracts and authority

What the capsule asks of the microkernel, the interface it serves, its
authority, and what it keeps.

## Microkernel contract

- `MkDeviceList` finds the controller: 8086:7010 or 8086:7111, class 01h
  subclass 01h, the bus master window in BAR4 (16 ports), and for each
  channel its command block (BAR `2c`, 8 ports) and control register (BAR
  `2c + 1`). A channel in compatibility mode decodes the ISA addresses
  (0x1F0/0x3F6, 0x170/0x376); the kernel lists them in those BARs
  (`src/hardware/broker/legacy/attach.rs`), never the floppy
  controller ports beside 0x3F6.
- `MkDeviceClaim`; `MkPciConfigWrite` sets Bus Master and Interrupt Disable.
- `MkPioGrant` on BAR4 and on the two windows of each listed channel: every
  register access is a kernel `in` or `out` through a grant.
- `MkDmaMap` once, coherent and below 4 GiB: the descriptor table in the
  first page, a 64 KiB transfer buffer after it.
- No `MkMmioMap`, no `MkIrqBind`: nIEN holds each channel interrupt down
  and the driver polls the engine and the disk.
- `MkIpcRecv` serves `service:4288:driver.piix_ide0`; replies go to
  `endpoint.4294967355`.

## Interface contract

The block wire, `NBW1` (magic 0x4E425731, version 1, 20-byte header: magic,
version, op, flags, unit, request id, payload length). The reply echoes op,
flags, unit and id, then an `i32` status and the body of the op.

| Op | Value | Request | Reply body |
|---|---|---|---|
| `HEALTHCHECK` | 1 | none | none |
| `GEOMETRY` | 2 | none | sectors u64, 512 u32, 65536 u32, flags u32 (4: present) |
| `READ` | 3 | lba u64, count u32 (1..=128) | count * 512 bytes |
| `WRITE` | 4 | lba u64, count u32, then count * 512 bytes | none |
| `FLUSH` | 5 | none | none |
| `IDENTIFY` | 6 | none | 64 bytes: lengths, medium 5 (ATA), model, serial |

Units are drive slots: 0 the primary master, 1 the primary slave, 2 the
secondary master, 3 the secondary slave. Every op on a unit with no disk,
the health check among them, answers -6, which is how a client learns the
units. Driver statuses: -13 (the sender may not reach the medium), -22 (an
unknown op, a payload where none belongs, a count of 0 or over 128, a frame
that is not the wire), -90 (a payload whose length is not what the op
carries), -6 (a range past the disk), -19 (IDENTIFY of a name that is not
text). Device statuses: -5 (the disk or the engine reported an error, or
the engine was left with table unused), -110 (the disk did not finish in
10 s; the channel is reset).

## Authority

`CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`, `Pio`
(`CAPSULE_REQUIRED_CAPS = 0x198019`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Mmio`, `Irq` or `Network`. CoreExec
is for the pid of the driver: its serve loop also drains its reply
endpoint, and a reply no caller took comes back there; it is dropped
rather than answered, which would start a flood.

```text
allowed:   the PIIX IDE claim, its port windows, one DMA grant
forbidden: any other device, the floppy controller ports, network, files
```

Raw sectors hold every partition on a disk, another system files among
them, and the store the next boot trusts. Only the client of the kernel
(sender pid 0) and a sender the kernel says holds StoreWrite (the
installer, vfs) reach the medium; the kernel is asked on every request.
A health check stays open.

## Privacy and persistence

The driver keeps no sector beyond the request it serves; the buffer is
overwritten by the next. The console names each disk model and size and
never its serial number, which identifies the one machine.
