# capsule_driver_ehci: lifecycle, wire and release

This page covers what the capsule implements today, the wire format, the state
it owns, its operating rules, how it starts, runs and stops, how it fails, its
release target, the release evidence and the release checklist.

## Current implemented surface

Every EHCI controller on the machine is served, as one host
(server/many, shared with driver.uhci0 and driver.ohci0): an Intel ICH
or PCH has two ([`discover.rs:17-18`](../src/setup/discover.rs#L17-L18 "EHCI"), [`host.rs:17-18`](../src/setup/host.rs#L17-L18 "controller")).
Their root ports are numbered on in PORT_STATUS; slots are those of the host, each bound to the controller whose port it is
addressed on ([`mod.rs:16-22`](../../capsule_driver_uhci/src/server/many/mod.rs#L16-L22 "controller")). Each controller hands its
own full- and low-speed ports to its own companions ([Capsule.mk](../Capsule.mk#L1-L3 "ehci")).

Up to 15 root ports a controller ([`port.rs:21`](../src/facts/port.rs#L21 "PORTS_MAX")), high-speed devices on them. Each
port is decided once connected: K-state (low speed) goes to the companion
unreset; after a reset, a port left disabled (full speed) goes too ([`route.rs:17-20`](../src/hc/route.rs#L17-L20 "K")). The
async ring holds a head, the control QH of address 0, a control QH per slot
and two bulk QHs per slot, and two second pairs ([`layout.rs:29-40`](../src/sched/layout.rs#L29-L40 "QHs")). The second pairs
(OP_CONFIGURE_BULK2, 0x23) are the data pipes of UAS, taken by slots as they come, named as pair 1 in
the second byte of the bulk ops ([`bulk2.rs:16-20`](../src/server/handlers/bulk2.rs#L16-L20 "OP_CONFIGURE_BULK2")), never polled
([`poll.rs:17`](../src/server/handlers/poll.rs#L17 "first")). Eight
interrupt QHs sit on the periodic list, each without a micro-frame mask until
armed ([`lists.rs:20-21`](../src/sched/lists.rs#L20-L21 "periodic")). A QH is changed or taken back only out of the ring after the async
advance doorbell (or, periodic, after a frame with no micro-frame), so the
controller never holds a stale copy ([`take.rs:17-21`](../src/sched/take.rs#L17-L21 "QH"), [`park.rs:17-18`](../src/sched/park.rs#L17-L18 "periodic")).
Every wait is bounded by time ([`bounds.rs:21-40`](../src/facts/bounds.rs#L21-L40 "HANDOFF_MS")).

## Wire format

A 20-byte header (magic `NXHC`, version, op, flags, reserved, request id,
payload length), then a 4-byte status and the payload of the op, as driver.xhci0
([`header.rs:21-24`](../src/wire/header.rs#L21-L24 "MAGIC")).

## State ownership

The capsule owns the claim, the grants, the schedule and the slot table ([`claim.rs:17`](../src/setup/claim.rs#L17 "claim"),
[`host.rs:17-18`](../src/setup/host.rs#L17-L18 "controller")).
Each slot is the USB address of the device ([`table.rs:17-19`](../src/devices/table.rs#L17-L19 "slot")). Toggles live in the bulk and
interrupt QHs; control takes them from each qTD ([`qh.rs:29`](../src/sched/qh.rs#L29 "toggle")).

## Operating rules

Every port goes to this controller (CONFIGFLAG) before any is decided ([`start.rs:17-20`](../src/hc/start.rs#L17-L20 "controller")).
A slot given back takes its bulk QHs back at DATA0 and parks its
interrupt QHs: a frame is let pass before a QH is emptied, and a
controller whose frames stop is stopped as a dead one is ([`park.rs:17-21`](../src/sched/park.rs#L17-L21 "periodic"),
[`qh.rs:49`](../src/sched/qh.rs#L49 "DATA0")); the give-back then answers E_IO ([`slots.rs:56`](../src/server/handlers/slots.rs#L56 "E_IO")).
A port that turns out not high speed is that of the companion ([`route.rs:17-20`](../src/hc/route.rs#L17-L20 "K")).

## Runtime lifecycle

With no controller it logs one line and exits `EXIT_ABSENT` before
claiming anything; a failed bring-up is retried on the shared bounded
schedule and ends in `EXIT_GAVE_UP` ([`start.rs:23-26`](../../libc/src/bringup/start.rs#L23-L26 "start"),
[`main.rs:41-54`](../src/main.rs#L41-L54 "EHCI")). Once up it serves until stopped ([`run.rs:17-20`](../src/run.rs#L17-L20 "loop")).
The kernel spawns it only where an EHCI controller is present
([`drivers_usb_hosts.rs:42-48`](../../../src/userspace/init/spawn_plan/drivers_usb_hosts.rs#L42-L48 "feature")).

## Failure model

The failure of a transfer is its reply ([`dispatch.rs:68-70`](../src/server/dispatch.rs#L68-L70 "fault")). Firmware that keeps the controller
past its bound, a refused grant or map, a controller that will not halt
or reset, or schedules that will not start fail the bring-up attempt ([`sequence.rs:17`](../src/setup/sequence.rs#L17 "bring"),
[`handoff.rs:29`](../src/setup/handoff.rs#L29 "BIOS_KEPT")), which releases the claim and with it every grant
([`claim.rs:17`](../src/setup/claim.rs#L17 "claim")).

## Release target

USB 2.0 sticks, disks and network adapters on the EHCI of QEMU, VirtualBox and
VMware and on chipsets with EHCI and companion hosts ([Capsule.mk](../Capsule.mk#L1-L3 "ehci")).

## Release evidence

`ehci_proofs` on the host ([Cargo.toml](../../ehci_proofs/Cargo.toml#L8 "package")), 60 tests passed in a run on 2026-12-21. No boot yet.

## Release checklist

- In the features of an image: `microkernel-driver-ehci` ([`Cargo.toml:1562-1566`](../../../Cargo.toml#L1562-L1566 "microkernel")).
- A QEMU `-device usb-ehci -device usb-storage` boot reading the stick.
- VirtualBox with USB 2.0 (EHCI + OHCI): a stick on EHCI, the tablet on
  OHCI.
