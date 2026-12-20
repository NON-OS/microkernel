# capsule_driver_ehci

Status: wired and signed. The kernel mirror (`src/hardware/ehci_capsule`)
embeds and spawns it under `nonos-capsule-driver-ehci` (the
`microkernel-driver-ehci` build) when the inventory sees `UsbEhci`, a
function of class 0Ch, subclass 03h, interface 20h. `driver.ehci0` is held
to the USB class drivers. Its trust set is in `nonos-data/trust/capsules`,
and the Standard image carries it (`microkernel-full-gui`).

## Role

`capsule_driver_ehci` drives an EHCI host controller, the USB 2.0 host of
chipsets before xHCI and of QEMU (`usb-ehci`, `ich9-usb-ehci1`),
VirtualBox (8086:265c) and VMware (15ad:0770), and serves high-speed
devices on `driver.ehci0` with the host wire `driver.xhci0` serves. Full-
and low-speed devices are handed to the companion host (UHCI or OHCI),
whose own capsule serves them; the class drivers search every host.

```text
class driver --NXHC--> driver.ehci0 --MMIO grant, DMA region--> EHCI --> high speed
                                                    |
                                     port owner --> companion (driver.uhci0 / ohci0)
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Explicit non-goals today

No isochronous transfers, interrupts, suspend or 64-bit addressing.
Hubs are served: OP_CONFIGURE_HUB (0x21) marks
a slot a hub, and OP_ADDRESS_ROUTED (0x20) addresses a device below one
without resetting the root port. A full- or low-speed device below a
high-speed hub (the rate-matching hub of an Intel PCH from the 5 series
on, or any USB 2 hub) is reached by split transactions through that
the TT of hub: its QHs carry its speed, the TT hub address and port, and an
interrupt QH completes in micro-frames 2 to 4 (sched/link.rs).

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/ehci_proofs && cargo test --release)`.
