# capsule_driver_rtl8139: lifecycle and failures

How the capsule starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

The capsule claims the NIC with Bus Master off, takes the PIO grant,
allocates packet buffers, resets the part, draws a station address, names
the receive buffer and transmit slots, turns Bus Master on, enables both
engines, and serves raw-frame IPC. It polls and binds no interrupt.

A transmit watchdog runs on every send: frames in flight with the link up
and none finished for 6 s is a hung transmitter, and the part is reset and
started over under the same station address, Bus Master staying on.

net.core asks for the link every second (`OP_LINK_STATUS`). The first
answer, and each that differs from the one last said, is said once on the
console: `rtl8139: link up`, or `rtl8139: link down: the cable is out, or
nothing answers at its other end`.

Teardown is stop, reset, Bus Master off (the masked Command write, which
names the bit it changes; the plain one only ORs bits on), then
`MkDeviceRelease`, which is the real guard: it clears Bus Master with a
read-back before freeing every grant.

## Failure model

With no supported card in the device list the capsule logs one line and exits
`EXIT_ABSENT` (2) before claiming anything. A card that is present but fails
setup or programming gives back every grant, and the attempt is repeated on
the shared bounded schedule (`nonos_libc::bring_up`: seven tries, sleeping
between them); running out exits `EXIT_GAVE_UP` (6).

A failure once the DMA grants are taken gives the device back as teardown
does. A hung transmitter is logged (`tx hang, reset: done` or the step that
failed), and a failed reset is tried again a whole watchdog bound later.
TX/RX errors are reported as NIC faults. Empty RX is non-fatal. Port access remains broker-mediated for every
hardware read/write.

## Current implemented surface

- Builds as a signed driver capsule.
- Claims the NIC and owns the port and DMA broker path.
- Advertises `driver.rtl8139_0`.
- Keeps protocol handling above the driver boundary.
- Reports command, link, interrupt, RX, TX, and software cursor state without
  reading counters that clear on access.
- Is one of the wired cards `net.core` and `net.l2` look up by name.
