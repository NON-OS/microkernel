# capsule_driver_uvc

Status: wired and signed. The kernel mirror (`src/hardware/uvc_capsule`)
embeds and spawns it under `nonos-capsule-driver-uvc` wherever the inventory
sees a USB host, after the hub walker. Its trust set is in
`nonos-data/trust/capsules`; `microkernel-full-gui` does not name it, so no
shipped image carries it. No capsule holds CameraCapture until the project
decides who may capture, so today nothing streams.

## Role

`driver.uvc0` drives a USB Video Class camera on the port of any USB host,
root or virtual (behind a hub). It claims the camera video streaming
interface, negotiates a format with PROBE and COMMIT, reads isochronous
IN payloads through `driver.xhci0`, and assembles them into whole frames.
The kernel never sees a camera, so this driver is the gate: a frame goes
only to a peer that holds CameraCapture.

```text
peer --OPEN/START--> uvc0 --MkCapCheck(peer, CameraCapture)--> kernel
uvc0 --PROBE/COMMIT, SET_INTERFACE--> host --> camera
uvc0 --OP_ISOCH_IN batches--> xhci0 --> payloads --> whole frame
peer --READ_FRAME--> uvc0 (4000-byte pieces); uvc0 --NCMP 0x000A--> compositor
```

The class parsing, the probe, the alternate setting choice and the frame
assembly are `nonos_uvc`. This capsule holds the gate (`src/gate.rs`),
the camera wire (`src/wire.rs`, `src/ops.rs`, `src/listing.rs`), the
isochronous batches (`src/isoch.rs`, `src/batch.rs`, `src/stream.rs`) and
the compositor notice (`src/notify.rs`).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No bulk-streaming cameras, no still capture, no camera controls
(exposure, focus), no H.264 or frame-based formats, no shared-memory
frames: a frame crosses the wire in 4000-byte pieces.
