# capsule_driver_usb_audio: lifecycle, failures and the implemented surface

How `capsule_driver_usb_audio` starts, serves and fails, and what it implements today; part of [capsule_driver_usb_audio](../README.md).

## Runtime lifecycle

Spawned once, where an xHCI controller is. It looks for a device every second until one binds, serves
requests between batches while the stream runs, and waits in the kernel
when it does not.

## Failure model

A port that fails to bind is retried up to three times, then left until its
device is replugged or a minute passes. A bound device that fails three
batches in a row is given back (its slot disabled) and the search resumes.
Requests are answered throughout, with -19 while there is no device.

## Current implemented surface

- One device, one playback stream, 48 kHz stereo 16-bit only, USB Audio
  1.0 or 2.0.
- Each batch is up to 8 ms of sound (at most 31 packets and 4032 bytes),
  sent with OP_ISOCH_OUT; the call returns at once while driver.xhci0 holds
  fewer than 12 batches (about 100 ms), then when the oldest has played,
  which paces the loop. A stream that runs short plays silence.
- Three failed batches in a row give the device back and the search resumes.
