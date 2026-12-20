# capsule_driver_xhci: runtime and the implemented surface

How the driver starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

The capsule claims xHCI, maps MMIO, asks for MSI-X or MSI, halts and resets the
controller, allocates controller DMA state, only then turns bus mastering on,
hands the controller its DCBAA and rings, starts it, runs a No-op command, and
serves controller status IPC. Callers may then enable a controller slot and must
disable it if enumeration fails or a device is removed. Each slot is its
enabling those of client: no other may name it, and once that pid has exited, its slots
are disabled within a second and their ports come back. Teardown, and a bring-up
that fails once the controller was started, gives the controller up in one
order: halted (RUN cleared, HCH within a deadline), reset, bus mastering off,
the device released, and only then any DMA frame freed
([`src/setup/teardown.rs`](../src/setup/teardown.rs)). The kernel `MkPciConfigWrite` ORs a Command write
into the register until its K6 change lands, so today the release clears Bus
Master Enable.

## Failure model

Setup failure rolls back every prior grant. Controller-not-ready and command
timeout paths abort promotion. With no xHCI controller in the device list the
capsule logs one line and exits `EXIT_ABSENT` (2) before claiming anything; a
controller that is present but fails setup is retried on the shared bounded
schedule (`nonos_libc::bring_up`: seven tries, sleeping between them), and
running out logs the last cause and exits `EXIT_GAVE_UP` (6). A completion wait
with no interrupt bound spins, then yields a bounded number of times, then
sleeps between polls, so a controller that stops answering costs wakeups, not a
core. Slot enable failures return deterministic protocol errors and do not mark
the slot table. Address Device owns its output device context, input context,
and EP0 ring through the slot table; Disable Slot clears the matching DCBAA
entry and drops those DMA grants. An Address Device that fails keeps them, and
the DCBAA entry, until Disable Slot, as it keeps what a failed controller may
still reach; a request buffer whose endpoint could not be brought back stays
until the controller has passed its TRBs. A command that times out is aborted,
the events that leaves are consumed, never taken for the answer of the next command,
and one the controller never took up is made a No Op; Address Device is given up
after 500 ms, other commands after 5 s. A ring never holds more than 62 TRBs the
controller has not run. A controller whose USBSTS reads all ones or shows a Host
System or Host Controller Error, or whose command ring an abort cannot stop, is
refused (`E_NODEV`) and brought back by halt, reset, CNR clear and fresh rings,
at most three times ([`src/setup/revive.rs`](../src/setup/revive.rs)). After a revival every slot id a
client held is void: the client must enable a slot again before it uses one.
Device class requests remain outside this capsule.

## Current implemented surface

- Claims every xHCI controller on the machine, the chipset first (a
  Thunderbolt or USB4 controller comes after it), and serves them all behind
  `driver.xhci0`: root ports are numbered across the controllers (the
  primary from 1) and slot ids are the server, bound to a controller
  at Address Device ([`src/server/mux.rs`](../src/server/mux.rs)). With one controller every request
  goes to it unchanged. Controllers after the first are best effort.
- Maps BAR0 up to 512 KiB, enough for the doorbells and the extended
  capability list (Intel puts DBOFF at 0x3000 and xECP near 0x8000), and
  binds one MSI-X vector when it can, or MSI on Intel PCH controllers, which
  have MSI only; INTx is disabled in the PCI command register either way. A
  controller whose port registers would lie past the mapping is refused.
- Takes the controller from firmware through USBLEGSUP inside the mapped
  window, waits for CNR, waits 1 ms after HCRST (the need of an Intel host, as observed, unverified).
- Reads the Supported Protocol capabilities, so each root port is known as
  USB 2 or USB 3, and powers every port at start.
- Serves controllers without 64-bit addressing (AC64 clear) with DMA kept
  below 4 GiB, and sizes scratchpads by the PAGESIZE register.
- Allocates DCBAA, scratchpads, command ring, event ring, and ERST.
- Halts and resets the controller.
- Waits for CNR clear and starts the controller.
- Issues a No-op command.
- Serves controller and port status over IPC.
- Issues Enable Slot and returns the controller-assigned slot id.
- Tracks enabled slots in capsule-local bounded state.
- Issues Disable Slot and frees the slot on success or Slot Not Enabled.
- Debounces a connect for 100 ms, resets USB 2 ports (with 50 ms
  recovery), uses an already enabled USB 3 port as it is, warm-resets a USB
  3 link in Inactive or Compliance, and never writes PED back as one.
- Settles the EP0 max packet size of a full-speed device from the first 8 bytes
  of its device descriptor and Evaluate Context.
- Converts bInterval to the Interval of the controller by speed, configures
  several interrupt-IN endpoints per device (a keyboard and mouse receiver),
  and copies the output Slot Context into every Configure Endpoint.
- Recovers an endpoint after a STALL, other error or timeout (Reset or Stop
  Endpoint, then Set TR Dequeue Pointer), and aborts a command that does not
  complete in 5 s (Address Device: 500 ms).
- Addresses devices below hubs (route string, TT hub slot and port for low
  and full speed devices behind a high-speed hub) and sets the Hub flag of a hub,
  Number of Ports, TT Think Time and MTT through Configure Endpoint; every
  value the hub class driver sends is bounded first (five tiers, the hub
  port count, speeds the ports of the hub carry).
- Gives interrupt-IN endpoints their whole payload per service interval:
  high-bandwidth high-speed and bursting SuperSpeed endpoints (Max Burst
  Size, Max ESIT Payload).
- Builds 32-byte or 64-byte xHCI input contexts from HCCPARAMS1.CSZ.
- Installs per-slot output contexts in DCBAA.
- Allocates a per-slot EP0 transfer ring.
- Issues Address Device and stores per-slot enumeration resources.
- Runs EP0 `GET_DESCRIPTOR(Device)` and returns the raw 18-byte descriptor.
- Runs EP0 `GET_DESCRIPTOR(Configuration)` and returns bounded raw bytes for
  class-capsule discovery.
- Runs class control transfers, interrupt-IN polls, and bulk IN and OUT
  transfers for the HID, mass-storage and network drivers, a polled bulk IN
  that answers at once (`OP_BULK_IN_POLL`), and isochronous OUT streams for
  the audio driver, two batches on a ring sized for both. A transfer event must name
  the slot and endpoint its TRB is on, and an interrupt-IN residual past the
  the payload of the endpoint hands up no bytes. A report that lands while another
  wait reads the ring is kept for its own poll, every one of them, and a
  disabled slot are dropped; an IN data stage sets ISP, so a short answer
  is reported as the bytes the device sent.
