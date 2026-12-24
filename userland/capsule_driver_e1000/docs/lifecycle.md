# capsule_driver_e1000: lifecycle, failures and the implemented surface

How `capsule_driver_e1000` starts, serves and fails, and what it implements today; part of [capsule_driver_e1000](../README.md).

## Runtime lifecycle

The capsule claims the NIC with Bus Master off, maps BAR0, allocates RX/TX
DMA rings, stops and resets the device, draws a locally administered station
address with `CryptoRandom` (the EEPROM address is not used), names both
rings, turns Bus Master on, enables the engines, and serves raw-frame IPC. It
polls the rings and enables no interrupt.

The link, asked by net.core every second, is said on the console when it
changes: `driver.e1000: link up 1000 Mb/s full duplex` with its speed and
duplex, or `driver.e1000: link down: the cable is out, or nothing answers at
its other end`. A card pulled out of the machine reads all ones, which has
the link bit set; it is down all the same, and said as `driver.e1000: link
down: the card does not answer, its registers read as one pulled out does`
([constants/status.rs](../src/constants/status.rs)).

A transmit watchdog runs on every send: frames in flight with the link up
and none completed for 5 s is a hung transmitter, and the part is reset and
both rings restarted under the same station address, Bus Master staying on.

Teardown is stop, reset, Bus Master off (the masked Command write, which
names the bits it changes; the plain one only ORs bits on), then
`MkDeviceRelease`, which is the real guard: it clears Bus Master with a
read-back before freeing every grant.

## Failure model

With no e1000 in the device list the capsule logs one line and exits
`EXIT_ABSENT` (2) before claiming anything. A card that is present but fails
setup or programming gives back every grant, and the attempt is repeated on
the shared bounded schedule (`nonos_libc::bring_up`: seven tries, sleeping
between them); running out exits `EXIT_GAVE_UP` (6).

A failure once the DMA grants are taken gives the device back as teardown
does. A hung transmitter is logged (`tx hang, reset: done` or the step that
failed) and a failed reset is tried again a whole watchdog bound later.
The reset is the resume half of the driver's suspend and resume pair
([`src/init/suspend.rs`](../src/init/suspend.rs)): Bus Master stays off
until the part is reset and both rings are named again, as after a sleep
that cleared the Command word;
release runs the suspend half.
Runtime TX failure returns a NIC fault without retrying inside the kernel. RX
empty is non-fatal. Link-down is reported to callers rather than hidden.

## Current implemented surface

- Claims an e1000 PCI NIC through the broker.
- Maps BAR0 and resets/programs device registers.
- Allocates RX/TX descriptor rings and packet buffers through `MkDmaMap`.
- Draws a new locally administered station address every boot
  ([`src/init/station_address.rs`](../src/init/station_address.rs), through `nonos_mac`).
- Serves link, MAC, RX packet, and TX packet operations over IPC.
- Serves a side-effect-free register/ring state snapshot over IPC.
- Gives the device back, part stopped and reset, on setup failure and
  teardown; resets a hung transmitter in place.
