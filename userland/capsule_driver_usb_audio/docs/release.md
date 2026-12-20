# capsule_driver_usb_audio: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_usb_audio`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_usb_audio](../README.md).

## Wire format

As `driver.hda0`: a 20-byte NHDA header (`NHDA`, version, op, flags, request
id, payload length), then a 4-byte status and the payload of the op.

## State ownership

The capsule owns its queue and its slot on driver.xhci0. The isoch ring and
its buffer are those of driver.xhci0.

## Operating rules

No device access but through driver.xhci0. No reply to a request from
itself.

## Release target

USB headsets and speakers on machines whose HD Audio is missing or not
supported (SOF laptops, AMD ACP), through audio.server.

## Release evidence

`usb_audio_proofs` on the host; the held-table proofs in `kernel_proofs`.
No boot yet.

## Release checklist

- Signed as a separate step and added to the features of the desktop image.
- A QEMU `-device usb-audio` boot playing through `driver.usb_audio0`.

## Real hardware bring-up checklist

- A full-speed headset (most are) and a high-speed DAC both bind and play;
  a USB Audio 2.0 DAC with a programmable clock and one with a fixed one.
- An asynchronous device plays without audible drift over a few minutes:
  no feedback endpoint is read, so its clock is not followed.
- Unplugging mid-stream gives the device back and replugging binds again.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/usb_audio_proofs && cargo test --release)`.
Handbook: [drivers](../../../docs/drivers/README.md).
