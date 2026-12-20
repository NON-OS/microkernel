# capsule_driver_fido: the contracts, the wire and authority

This page covers the system calls the capsule makes, the interface it serves, the wire format and the authority it holds.

## Microkernel contract

- `MkServiceLookup` finds each USB host; every report to the key is an
  IPC call to its host.
- `MkIpcRecvFrom` serves `service:4526:driver.fido0`; `MkIpcReply`
  answers. The kernel delivers nothing to it until the held table names a
  client.
- `MkPidAlive` asks whether the client holding the key is still there.
- `MkMmap` for the heap; `MkDebug` for the `[fido]` lines, when granted.

## Interface contract

NFID version 1: the host wire 20-byte header with magic `NFID`; a
the payload of reply starts with a 4-byte status. Every op but HEALTHCHECK
answers -19 while there is no key, and every op but HEALTHCHECK and OPEN
-1 from a caller that does not hold it.

- `HEALTHCHECK` (1): 0.
- `OPEN` (2): `vendor u16, product u16, caps u8, major u8, minor u8,
  build u8` (CTAPHID capabilities and the key version). -16 while a
  live client holds the key.
- `CLOSE` (3): a running request is cancelled.
- `CBOR` (4) 1 to 4000 bytes: 0 once sent; -16 while one runs.
- `RESULT` (5): the answer, status byte first, as the key gave it. -11
  with `keepalive u8` while it runs (0 nothing yet, 1 working, 2 waiting
  for a touch); -5 with `code u8` when the key sent CTAPHID_ERROR, -5
  alone for a broken answer; -110 when the key said nothing for 5 s; -90
  for an answer over 4000 bytes; -22 with none asked.
- `CANCEL` (6): CTAPHID_CANCEL; the key ends the request with its own
  status, which RESULT gives.

## Wire format

As above; every field little-endian. To the key, CTAPHID (as recalled,
unverified): 64-byte reports, INIT 86h, CBOR 90h, CANCEL 91h, KEEPALIVE
BBh, ERROR BFh. INIT is taken only with the nonce the driver sent and a channel neither 0
nor broadcast; a message is at most 7609 bytes, its continuations 0 to 127
in order, another channel reports never spliced in, and one opened
again before it ended is broken. KEEPALIVE is taken only with one byte,
status 1 or 2; ERROR only with one byte, its code passed up. To the host, the host wire (`NXHC`): CONTROL_TRANSFER,
ALLOC_TRANSFER_RING (0x09), INTERRUPT_IN (0x0E), INTERRUPT_OUT (0x25),
CLAIM_INTERFACE (0x26) and SLOT_OF_PORT (0x27).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. `CAPSULE_OPTIONAL_CAPS =
0x100`: Debug, in a serial-debug build only. No Driver, DeviceEnum, Mmio,
Irq, Dma, Pio or Crypto: it reaches the key only through a host, and its
INIT nonce only has to tell its own answer apart. Its endpoint is held to
no one: a key signs for whoever reaches it once touched, so who may ask is
the project to decide.
