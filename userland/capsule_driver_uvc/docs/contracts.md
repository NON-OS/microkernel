# capsule_driver_uvc: contracts, authority and privacy

What `capsule_driver_uvc` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_uvc](../README.md).

## Microkernel contract

- `MkServiceLookup` finds each USB host and the compositor; every request
  to a device is an IPC call to its host.
- `MkIpcRecvFrom` serves `service:4518:driver.uvc0`; `MkIpcReply`
  answers. The endpoint is not held: the bit is the gate.
- `MkCapCheck(peer, CameraCapture)` at every OP_OPEN and OP_START.
- `MkMmap` for the heap; `MkDebug` for the `[uvc]` lines, when granted.

## Interface contract

NUVC version 1: the host wire 20-byte header with magic `NUVC`; a
the payload of reply starts with a 4-byte status.

- `HEALTHCHECK` (1): 0.
- `OPEN` (2): the camera ids, formats and frame sizes. -1 without
  CameraCapture, -19 with no camera.
- `START` (3) `format u8, frame u8, 0, 0, interval u32`: the most bytes a
  frame takes. -1 without the bit, -16 while another peer streams, -22
  on a host without isochronous IN.
- `READ_FRAME` (4) `offset u32`: `sequence, total, offset`, then up to
  4000 bytes of the last whole frame. -11 before the first frame, -19 once
  the camera ended the stream (unplugged, or three batches lost).
- `STOP` (5): 0. READ_FRAME and STOP are the streaming peer alone.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. Debug is optional. No
Driver, Mmio, Irq or Dma: it reaches the camera only through a host. It
asks about CameraCapture; it never holds it.

## Privacy and persistence

Only the last whole frame is held, in memory, and only while a stream
runs; STOP, a failed stream or a camera that leaves drops it. The bit
is asked again at every START, not at every read. Nothing is written
anywhere. No stream starts for a peer without the bit.
