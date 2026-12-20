# capsule_driver_usb_mic: release, hardware bring-up and verification

This page covers the release target, the release evidence and checklist, the real hardware bring-up checklist, and how the capsule is verified.

## Release target

Headset and webcam microphones and USB microphones on xHCI, captured for
a peer the project grants MicrophoneCapture.

## Release evidence

`usb_mic_proofs` covers the capture alternate in 1.0 and 2.0 descriptors
(and that a playback alternate sync or feedback endpoint is none), the
gate, the ring and the framing. The shared class code is also covered by
`usb_audio_proofs`, the indicator notice and batch reader by `uvc_proofs`.
`kernel_proofs` covers the spawn and the held table. No boot yet.

## Release checklist

- Open: which capsule may hold MicrophoneCapture.
the indicator of - G-26 merged.
- Signed as a separate step and added to the features of an image.

## Real hardware bring-up checklist

- A full-speed USB headset mono microphone: a READ loop hears speech
  with no overrun.
- A high-speed USB Audio 2.0 microphone with a programmable clock.
- The indicator on while capturing and off after STOP or unplug.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/usb_mic_proofs && cargo test --release)`, with
`usb_audio_proofs`, `uvc_proofs` and `kernel_proofs`.
