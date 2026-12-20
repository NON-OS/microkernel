# capsule_driver_usb_mic

Status: wired and signed. The kernel mirror (`src/hardware/usb_mic_capsule`)
embeds and spawns it under `nonos-capsule-driver-usb-mic` wherever the
inventory sees a USB host, after the hub walker. Its trust set is in
`nonos-data/trust/capsules`; `microkernel-full-gui` does not name it, so no
shipped image carries it. No capsule holds MicrophoneCapture until the
project decides who may capture, and the indicator of the compositor for it
is still to come, so today nothing is captured.

## Role

`driver.usb_mic0` captures from a USB Audio 1.0 or 2.0 microphone (a
those of headset, those of a webcam, a standalone one) on any USB host port, root or
virtual. The kernel never sees a microphone, so this driver is the gate:
sound goes only to a peer that holds MicrophoneCapture, while the
compositor shows that the microphone is on.

```text
peer --OPEN/START--> usb_mic0 --MkCapCheck(peer, MicrophoneCapture)--> kernel
usb_mic0 --NCMP 0x000A kind 2--> compositor (status 0, or no stream)
usb_mic0 --SET_INTERFACE, rate--> host --> device
usb_mic0 --OP_ISOCH_IN batches--> xhci0 --> ring --> peer READ
```

It shares its class code with `driver.usb_audio0` (`uac/`, `rate.rs`,
`xhci/portsc.rs`, `xhci/speed.rs`), and the isoch batch reader and the
indicator notice with `driver.uvc0` (`batch.rs`, `indicator.rs`), each
mounted by path. Its own are the gate (`src/gate.rs`), the capture ring
(`src/ring.rs`), the wire (`src/wire.rs`, `src/frame.rs`, `src/ops.rs`,
`src/reads.rs`) and the stream (`src/begin.rs`, `src/start.rs`,
`src/stream.rs`, `src/xhci/isoch.rs`).

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contract.md)
- [The implemented surface, state, operating rules, privacy, the lifecycle and failures](docs/runtime.md)
- [Release target, evidence, checklists and verification](docs/release.md)

## Explicit non-goals today

No rates but 48 kHz, no 24-bit, no more than two channels, no volume or
mute controls, no feedback endpoint, no shared-memory path (a read moves
4000 bytes at most), and no isochronous IN on EHCI, OHCI or UHCI.
