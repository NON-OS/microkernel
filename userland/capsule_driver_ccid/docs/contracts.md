# capsule_driver_ccid: contracts, wire and authority

What the driver needs from the kernel, what it serves and how, and the authority it holds.

## Microkernel contract

- `MkServiceLookup` finds each USB host; every request to the reader is an
  IPC call to its host.
- `MkIpcRecvFrom` serves `service:4524:driver.ccid0`; `MkIpcReply`
  answers. The kernel delivers nothing to it until the held table names a
  client.
- `MkPidAlive` asks whether the client holding the reader is still there.
- `MkMmap` for the heap; `MkDebug` for the `[ccid]` lines, when granted.

## Interface contract

NCCD version 1: the host wire 20-byte header with magic `NCCD`; a
the payload of reply starts with a 4-byte status. Every op but HEALTHCHECK
answers -19 while there is no reader, and every op but HEALTHCHECK and
OPEN -1 from a caller that does not hold it. A command the reader failed
answers -5 with `bError u8, icc u8` (icc 2: no card); -110 when the reader
said nothing in time.

- `HEALTHCHECK` (1): 0.
- `OPEN` (2): `vendor u16, product u16, max_slot u8, 0, 0, 0, features
  u32`. -16 while a live client holds the reader.
- `CLOSE` (3): every slot the holder powered is powered off.
- `POWER_ON` (4) `slot u8`: the ATR of the card, 2 to 33 bytes; a reader that
  hands up anything else is answered -5, with the slot still powered so
  `CLOSE` powers it off.
- `POWER_OFF` (5) `slot u8`: 0.
- `STATUS` (6) `slot u8`: `icc u8, changed u8, 0, 0`; `changed` is 1 when
  the reader said the slot changed since the last STATUS.
- `TRANSMIT` (7) `slot u8, 0, 0, 0`, then one command APDU: the response
  APDU. -22 for one longer than the message of the reader, -90 for a response
  longer than 4000 bytes.

## Wire format

As above; every field little-endian. To the reader, CCID 1.1 bulk
messages (as recalled, unverified): PC_to_RDR_IccPowerOn (62h),
IccPowerOff (63h), GetSlotStatus (65h), XfrBlock (6Fh); RDR_to_PC_DataBlock
(80h), SlotStatus (81h), NotifySlotChange (50h). To the host, the host
wire (`NXHC`): CONFIGURE_BULK, CONTROL_TRANSFER, BULK_OUT, BULK_IN_POLL,
RESET_BULK, ALLOC_TRANSFER_RING (0x09) and INTERRUPT_IN (0x0E).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. `CAPSULE_OPTIONAL_CAPS =
0x100`: Debug, in a serial-debug build only. No Driver, DeviceEnum, Mmio,
Irq, Dma or Pio: it reaches the reader only through a host. Its endpoint
is held to no one: a card signs, decrypts and opens doors for whoever
reaches its reader, so who may is the project to decide.
