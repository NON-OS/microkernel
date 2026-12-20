# capsule_driver_uvc: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_uvc`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_uvc](../README.md).

## Wire format

The camera wire of the [interface contract](contracts.md#interface-contract). To the host it speaks the host wire (`NXHC`):
ENABLE_SLOT, ADDRESS_DEVICE, CONTROL_TRANSFER, DISABLE_SLOT, and on
`driver.xhci0` OP_CONFIGURE_ISOCH (0x18) and OP_ISOCH_IN (0x1A). Every
field is little-endian.

## State ownership

The capsule owns the slot of the camera from its claim until the camera
leaves, the streaming endpoint bandwidth while a stream runs, and the
one session: which peer streams and how many frames it has had.

## Operating rules

One camera, one stream, one streaming peer at a time. The kernel is asked
about the bit at every OPEN and START; the answer is never cached. The
first claim of a port wins, so a camera another driver holds is left
alone.

## Release target

Built-in laptop webcams and external USB 2 webcams, uncompressed and
MJPEG, on xHCI, streaming to a peer the project grants CameraCapture.

## Release evidence

`uvc_proofs` covers the class descriptors of a modelled webcam, the
probe, the alternate setting choice, payload headers and frame assembly,
the batch reader, the gate and the listing. No boot yet.

## Release checklist

- Open: which capsule may hold CameraCapture.
- Signed as a separate step and added to the features of an image.

## Real hardware bring-up checklist

- The internal webcam of a laptop behind its internal hub: listed, a 640x480
  YUY2 stream and an MJPEG stream read whole.
- An external USB 2 webcam on an xHCI root port and behind a hub.
- The indicator of the compositor on while it streams and off after STOP.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/uvc_proofs && cargo test --release)`, which covers
the descriptors, the probe, frame assembly, the batch reader, the gate,
the indicator notice and the listing.
