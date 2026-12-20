# capsule_driver_usb_audio: contracts, authority and privacy

What `capsule_driver_usb_audio` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_usb_audio](../README.md).

## Microkernel contract

- `MkServiceLookup` finds `driver.xhci0`; every USB transfer is an IPC call
  to it.
- `MkIpcRecvFrom` serves `service:4246:driver.usb_audio0`; `MkIpcReply`
  answers.
- `MkServiceLookup` once for its own pid, to drop replies it sent itself;
  `MkMmap` for the heap.
- `MkDebug` for the log lines, when Debug is granted.

## Interface contract

NHDA, version 1, as `driver.hda0` frames it (its header, codec, errors and
output status are mounted, not copied):

- `HEALTHCHECK` (1): 0.
- `WRITE_PCM` (7): 1 to 4096 bytes of 48 kHz stereo s16le, queued whole;
  -11 while the 16 KiB queue cannot take it (the server pump retries),
  -19 with no device.
- `STREAM_START` (8): -19 with no device. `STREAM_STOP` (9): stops and drops
  what was queued.
- `OUTPUT_STATUS` (10): verdict 0 with the device vendor and product ids
  in the codec fields, the outputs (bit 0 speaker, 1 headphone, 2 line) and
  plugged for a worn device; verdict 1 with no device.

Other ops, and a payload on any op but WRITE_PCM, answer -22.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. Its own pid, which drops what
it sent itself, is read back through `MkServiceLookup`, so no CoreExec.
`CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build only, for
the log lines. No Driver, DeviceEnum, Mmio, Irq, Dma or Pio: the controller,
its DMA and the buffers of the stream are those of driver.xhci0.

## Privacy and persistence

The queue holds at most 85 ms of what is playing; nothing is written
anywhere or kept past the process.
