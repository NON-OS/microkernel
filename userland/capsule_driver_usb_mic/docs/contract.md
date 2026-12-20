# capsule_driver_usb_mic: the contracts, the wire and authority

This page covers the system calls the capsule makes, the interface it serves, the wire format and the authority it holds.

## Microkernel contract

- `MkServiceLookup` finds each USB host and the compositor; every request
  to the device is an IPC call to its host.
- `MkIpcRecvFrom` serves `service:4520:driver.usb_mic0`; `MkIpcReply`
  answers. The endpoint is not held: the bit is the gate.
- `MkCapCheck(peer, MicrophoneCapture)` at every OPEN and START.
- `MkMmap` for the heap; `MkDebug` for the `[usb-mic]` lines, when granted.

## Interface contract

NMIC version 1: the host wire 20-byte header with magic `NMIC`; a
the payload of reply starts with a 4-byte status. Samples are 48 kHz signed
16-bit little-endian, channels interleaved.

- `HEALTHCHECK` (1): 0.
- `OPEN` (2): `vendor u16, product u16, channels u8, 0, 0, 0, rate u32`.
  -1 without MicrophoneCapture, -19 with no microphone.
- `START` (3): `channels u8, 0, 0, 0, rate u32`. -1 without the bit, or
  when the compositor does not answer its indicator with 0; -16 while
  the stream runs of another peer; -22 on a host without isochronous IN.
- `READ` (4) `most u16`: `overrun u32` (bytes lost since the last read),
  then up to `most` (at most 4000) bytes of whole frames.
- `STOP` (5): 0. READ and STOP are the streaming peer alone.

## Wire format

As above; every field little-endian. To the host it speaks the host wire
(`NXHC`): CONTROL_TRANSFER, PORT_STATUS, and on `driver.xhci0`
OP_CONFIGURE_ISOCH (0x18) and OP_ISOCH_IN (0x1A).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. Debug is optional. No
Driver, Mmio, Irq or Dma: it reaches the microphone only through a host.
It asks about MicrophoneCapture; it never holds it.
