# capsule_driver_uhci: lifecycle, failures and the implemented surface

How `capsule_driver_uhci` starts, serves and fails, and what it implements today; part of [capsule_driver_uhci](../README.md).

## Runtime lifecycle

With no controller it logs one line and exits `EXIT_ABSENT` before
claiming anything; a failed bring-up is retried on the shared bounded
schedule and ends in `EXIT_GAVE_UP`. Once up it serves until stopped.

## Failure model

The failure of a transfer is its reply. I/O decode left off, a refused grant or
map, or a host reset that never clears fails the bring-up attempt, which
releases the claim and with it every grant.

## Current implemented surface

Every controller of its kind on the machine is served, as one host
(server/many, shared by driver.uhci0 and driver.ohci0): an Intel ICH
up to six UHCI functions, or the several OHCI of a chipset. Their root ports
are numbered on, controller after controller, in PORT_STATUS; slots are
those of the host, each bound to the controller whose port it is addressed on,
and every later request for it goes there. Up to eight controllers.

The two root ports of each controller, full- and low-speed devices, one
request at a time: control, interrupt and bulk transfers on one queue per
kind, the polled bulk IN on its own queue, every wait bounded by time.
