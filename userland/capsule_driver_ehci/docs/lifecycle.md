# capsule_driver_ehci: lifecycle, wire and release

This page covers what the capsule implements today, the wire format, the state
it owns, its operating rules, how it starts, runs and stops, how it fails, its
release target, the release evidence and the release checklist.

## Current implemented surface

Every EHCI controller on the machine is served, as one host
(server/many, shared with driver.uhci0 and driver.ohci0): an Intel ICH
or PCH has two. Their root ports are numbered on in PORT_STATUS; slots
are those of the host, each bound to the controller whose port it is addressed
on. Each controller hands its own full- and low-speed ports to its own
companions, and the companions' drivers serve every one of those too.

Up to 15 root ports a controller, high-speed devices on them. Each
port is decided once connected: K-state (low speed) goes to the companion
unreset; after a reset, a port left disabled (full speed) goes too. The
async ring holds a head, address the control QH of 0, a control QH per slot
and two bulk QHs per slot, and two second pairs (OP_CONFIGURE_BULK2,
0x23: The data pipes of UAS, taken by slots as they come, named as pair 1 in
the bulk ops' second byte, never polled), all built before the
controller runs; eight
interrupt QHs sit on the periodic list, each without a micro-frame until
armed. A QH is changed or taken back only out of the ring after the async
advance doorbell (or, periodic, after a frame with no micro-frame), so the
controller never holds a stale copy. Every wait is bounded by time.

## Wire format

A 20-byte header (magic `NXHC`, version, op, flags, reserved, request id,
payload length), then a 4-byte status and the payload of the op, as driver.xhci0.

## State ownership

The capsule owns the claim, the grants, the schedule and the slot table.
Each slot is the USB address of the device. Toggles live in the bulk and
interrupt QHs; control takes them from each qTD.

## Operating rules

Every port goes to this controller (CONFIGFLAG) before any is decided.
A slot given back takes its bulk QHs back at DATA0 and parks its
interrupt QHs: a frame is let pass before a QH is emptied, and a
controller whose frames stop is stopped as a dead one is, its QH emptied
only once it reads halted; the give-back then answers E_IO. A port that turns out not high speed is that of the companion.

## Runtime lifecycle

With no controller it logs one line and exits `EXIT_ABSENT` before
claiming anything; a failed bring-up is retried on the shared bounded
schedule and ends in `EXIT_GAVE_UP`. Once up it serves until stopped.

## Failure model

The failure of a transfer is its reply. Firmware that keeps the controller
past its bound, a refused grant or map, a controller that will not halt
or reset, or schedules that will not start fail the bring-up attempt,
which releases the claim and with it every grant.

## Release target

USB 2.0 sticks, disks and network adapters on those of QEMU, VirtualBox and
VMware EHCI and on chipsets with EHCI and companion hosts.

## Release evidence

`ehci_proofs` on the host (34 tests). No boot yet.

## Release checklist

- Signed as a separate step and added to the features of the image.
- A QEMU `-device usb-ehci -device usb-storage` boot reading the stick.
- VirtualBox with USB 2.0 (EHCI + OHCI): a stick on EHCI, the tablet on
  OHCI.
