# capsule_driver_rtl8169: lifecycle and failures

This page covers how the capsule starts, runs and stops, how it fails and what
it implements today.

## Runtime lifecycle

The capsule claims the NIC with Bus Master off, maps MMIO, identifies the
chip, allocates RX/TX DMA rings, stops and resets the part, draws a station
address, names both rings, turns Bus Master on, enables both engines, and
serves raw-frame IPC. It binds no interrupt.

A transmit watchdog runs on every send: the next slot still the part with
the link up for 6 s is a hung transmitter, and the part is reset and both
rings restarted under the same station address, Bus Master staying on.

Teardown is stop, reset, Bus Master off (the masked Command write, which
names the bits it changes; the plain one only ORs bits on), then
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
The reset is the resume half of the driver's suspend and resume pair
(`src/init/suspend.rs`): Bus Master stays off until the part is reset and
both rings are named again, as after a sleep that cleared the Command word;
release runs the suspend half.
Runtime TX/RX errors are reported to callers as device faults. Empty RX and link-down are ordinary reported states,
not kernel events.

## Current implemented surface

- Builds as a signed driver capsule.
- Uses MMIO/DMA broker primitives.
- Advertises `driver.rtl8169_0`.
- Keeps packet protocol state above the NIC driver boundary.
- Reports command, PHY, interrupt, config, ring-size, and software cursor state
  without reading counters that clear on access.
- Has a kernel mirror (`src/hardware/rtl8169_capsule`) and is one of the
  wired cards `net.core` and `net.l2` look up by name.
