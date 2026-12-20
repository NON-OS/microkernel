# capsule_driver_cdc_acm: the contracts

This page gives the microkernel contract of the driver, the interface it offers, its wire format and the authority it holds.

## Microkernel contract

- `MkServiceLookup` finds each USB host; every request to the device is an
  IPC call to its host.
- `MkIpcRecvFrom` serves `service:4522:driver.cdc_acm0`; `MkIpcReply`
  answers.
- `MkPidAlive` asks whether the client holding the line is still there.
- `MkMmap` for the heap; `MkDebug` for the `[cdc-acm]` lines, when granted.

## Interface contract

NACM version 1: the host wire 20-byte header with magic `NACM`; a reply
payload starts with a 4-byte status. Every op but HEALTHCHECK answers -19
while there is no line, and every op but HEALTHCHECK and OPEN -1 from a
caller that does not hold it.

- `HEALTHCHECK` (1): 0.
- `OPEN` (2): `vendor u16, product u16, protocol u8, capabilities u8, 0,
  0`. DTR and RTS are raised. -16 while a live client holds the line.
- `CLOSE` (3): DTR and RTS dropped, unread bytes forgotten.
- `WRITE` (4) 1 to 4000 bytes: `taken u32`.
- `READ` (5) `most u16`: up to that many bytes, none while none came.
- `SET_LINE` (6) `baud u32, stop u8, parity u8, data u8`: -22 for a line
  that is not one, or a device without line coding.
- `SET_CONTROL` (7) `lines u16`: bit 0 DTR, bit 1 RTS.
- `STATUS` (8): `state u16, 0, 0, queued u32`. State bits: 0 DCD, 1 DSR,
  2 break, 3 ring, 4 framing, 5 parity, 6 overrun; the last five are
  events since the previous STATUS.
- `BREAK` (9) `ms u16`: -22 on a device without SEND_BREAK.

## Wire format

As above; every field little-endian. To the host it speaks the host wire
(`NXHC`): CONFIGURE_BULK, CONTROL_TRANSFER, BULK_OUT, BULK_IN_POLL,
RESET_BULK, ALLOC_TRANSFER_RING (0x09) and INTERRUPT_IN (0x0E).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. `CAPSULE_OPTIONAL_CAPS =
0x100`: Debug, in a serial-debug build only. No Driver, DeviceEnum, Mmio,
Irq, Dma or Pio: it reaches the device only through a host. Its endpoint
is held to `app.terminal` alone: a modem dials out, a network path outside
the rules of the net stack, so anything more is the project to decide.
