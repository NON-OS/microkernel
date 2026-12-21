# capsule_driver_e1000e: lifecycle and failures

This page covers how the capsule starts, runs and stops, how it fails and what
it implements today.

## Runtime lifecycle

Discover, claim with Bus Master off, map, take DMA grants, then bring the
part up in the order of Linux (quiesce, PCH PHY workarounds, global reset,
hardware bits, address, link, rings), turn Bus Master on, enable both units
and serve IPC until the process ends.

An I219 whose status word asks for a descriptor flush at claim holds
descriptors fetched under a previous owner (a dead capsule, or firmware),
and they may name frames since freed. No datasheet in the tree says that
rewriting TDBAL/RDBAL drops them, so the driver fails closed: Bus Master
does not go on for a flush, and the part is reset with Bus Master off. A
reset that does not complete ends the attempt as `I219 descriptors pending,
a function reset is needed`, Bus Master never on, and the device goes back.
The K10a function level of the kernel reset at claim clears those descriptors
wherever the function offers FLR, so the word should read clear by then.
The flush (Linux e1000_flush_desc_rings) runs only on descriptors the
the rings of the driver gave the part: before the reset of a transmit-hang recovery,
and at teardown.

A transmit watchdog runs on every send: frames in flight with the link up
and none completed for 5 s is a hung transmitter. The part is quiesced and
reset with Bus Master off, both rings restart from slot 0, and the part goes
back on the air under the same station address, Bus Master on again. That
is the resume half of the driver's suspend and resume pair
(`src/init/suspend.rs`); release runs the suspend half.

Teardown is stop (the I219 ring flush on the rings of the driver, then new
master requests blocked and waited out, both units stopped, DMA in flight
drained), Bus Master off (the masked Command write, which names the bits it
changes; the plain one only ORs bits on), reset, then `MkDeviceRelease`,
which is the real guard: it clears Bus Master with a read-back before
freeing every grant. A
setup that fails on a DMA grant, before any ring was programmed, stops an
older part the same way without the flush, and stops an I219 units
without the reset: a reset over descriptors it may still hold is the unit
hang the flush exists for, and the next attempt resets it with Bus Master
off as above.

## Failure model

No device: one line and `EXIT_ABSENT`. A failing step gives the device back
(once DMA grants are taken, stopped first as above), logs `e1000e: <step>`,
and the attempt is retried on the shared bounded schedule; running out is
`EXIT_GAVE_UP`. A hung transmitter is logged (`tx hang, reset: done` or the
step that failed), and a failed reset is tried again a whole watchdog bound
later. Link down and RX empty are answers, not errors.

## Current implemented surface

Device table for 64 IDs, polled RX/TX on legacy descriptors with 2048-byte
buffers, CRC stripped, short frames padded, ULP exit, SMBus to PCIe switch,
LANPHYPC toggle, I219 ring flush, K1 timing on pch_mtp and later, link
state lines.
