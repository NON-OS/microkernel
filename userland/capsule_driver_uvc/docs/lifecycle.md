# capsule_driver_uvc: lifecycle, failures and the implemented surface

How `capsule_driver_uvc` starts, serves and fails, and what it implements today; part of [capsule_driver_uvc](../README.md).

## Runtime lifecycle

Spawned once, after the USB hosts and usb_hub0. It looks for a camera
every second until one appears, then answers its inbox, and while a
stream runs it reads a batch between messages.

## Failure model

A camera that leaves ends the stream and gives its slot back; the next
search finds it again. Three failed batches in a row end the stream. Either
way the console says so in plain words, and the next READ_FRAME or STOP of
the peer that streamed is answered -19, the camera gone, until it STARTs
again; any other peer is refused (-1). START is
refused (-1) and the stream given back unless the compositor answers the
indicator notice with status 0: no indicator, no stream.

## Current implemented surface

- Uncompressed (YUY2, NV12) and MJPEG formats, every frame size listed.
- The smallest alternate setting whose bandwidth fits the committed
  payload size; if its endpoint cannot then be configured, alternate 0
  again, so a stream that never began holds no bandwidth.
- Isochronous IN on `driver.xhci0` only (ops 0x18 and 0x1A); EHCI, OHCI
  and UHCI cameras are listed but answer -22 at START.
- The compositor told when streaming starts and stops (NCMP op 0x000A),
  for the indicator; no stream starts unless it answers 0.
