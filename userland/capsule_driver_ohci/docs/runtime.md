# capsule_driver_ohci: runtime

This page covers what is implemented today, the wire format, the state the driver owns, its operating rules, what it keeps, its runtime lifecycle and its failure model.

## Current implemented surface

Every controller of its kind on the machine is served, as one host
(server/many, shared by driver.uhci0 and driver.ohci0): an Intel ICH
up to six UHCI functions, or the several OHCI of a chipset. Their root ports
are numbered on, controller after controller, in PORT_STATUS; slots are
those of the host, each bound to the controller whose port it is addressed on,
and every later request for it goes there. Up to eight controllers.

Up to 15 root ports a controller, full- and low-speed devices, one
request at a time. One control ED, eight interrupt EDs on the periodic
list, two bulk EDs per slot; the TDs of each ED run on one of two places and
the queue rests on the other, so the driver never rewrites a HeadP the
controller may be reading. Every wait is bounded by time; a run that
outlasts its bound is taken back with the ED skipped for a frame.

## Wire format

A 20-byte header (magic `NXHC`, version, op, flags, reserved, request id,
payload length), then a 4-byte status and the payload of the op, as driver.xhci0.

## State ownership

The capsule owns the claim, the grants, the schedule and the slot table.
Each slot is the USB address of the device. Toggles live in the EDs.

## Operating rules

The TDs of a transfer are taken back (done, halt cleared, or settled) before
its reply; the polled IN and the interrupt TDs are the ones left armed. A
slot given back retires its EDs, skipped and empty, back to DATA0.

## Privacy and persistence

Transfers pass through without being kept or logged. One console line at
start names the controller vendor and device.

## Runtime lifecycle

With no controller it logs one line and exits `EXIT_ABSENT` before
claiming anything; a failed bring-up is retried on the shared bounded
schedule and ends in `EXIT_GAVE_UP`. Once up it serves until stopped.

## Failure model

The failure of a transfer is its reply. A refused grant or map, an SMM driver
that keeps the controller, a host reset that never clears, or a
controller that will not become operational fails the bring-up attempt,
which releases the claim and with it every grant.
