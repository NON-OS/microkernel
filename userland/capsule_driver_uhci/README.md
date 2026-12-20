# capsule_driver_uhci

Status: wired and signed. The kernel mirror (`src/hardware/uhci_capsule`)
embeds and spawns it under `nonos-capsule-driver-uhci` (the
`microkernel-driver-uhci` build) when the inventory sees `UsbUhci`, a
function of class 0Ch, subclass 03h, interface 00h. `driver.uhci0` is held
to the USB class drivers. Its trust set is in `nonos-data/trust/capsules`,
and the Standard image carries it (`microkernel-full-gui`).

## Role

`capsule_driver_uhci` drives a UHCI host controller, the USB 1.1 host of
Intel and VIA chipsets and of QEMU PIIX3 (8086:7020) and VMware
(15ad:0774) virtual machines, and serves on `driver.uhci0` the host wire
`driver.xhci0` serves. The class drivers find it through
`src/services/registry/usb_hosts.rs` and use it unchanged.

```text
class driver --NXHC--> driver.uhci0 --PIO grant, DMA region--> UHCI --> devices
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No isochronous transfers, no interrupts, no suspend.
