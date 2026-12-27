# capsule_driver_ehci

Status: wired and signed. The kernel mirror (`src/hardware/ehci_capsule`,
[Capsule.mk](Capsule.mk#L21 "CAPSULE_KERNEL_MIRROR")) embeds and spawns it under
`nonos-capsule-driver-ehci` when the inventory sees `UsbEhci`
([`drivers_usb_hosts.rs:42-46`](../../src/userspace/init/spawn_plan/drivers_usb_hosts.rs#L42-L46 "nonos")),
a function of class 0Ch, subclass 03h, interface 20h
([`classify_serial_bus.rs:26`](../../src/hardware/inventory/classify_serial_bus.rs#L26 "UsbEhci")).
`driver.ehci0` is one of the USB hosts the kernel holds to the USB class drivers
([`usb_hosts.rs:29-30`](../../src/services/registry/usb_hosts.rs#L29-L30 "USB_HOSTS")). Its trust
set is in `nonos-data/trust/capsules`
([driver_ehci.manifest.bin](../../nonos-data/trust/capsules/driver_ehci.manifest.bin)), and both
the `microkernel-driver-ehci` build and the Standard image (`microkernel-full-gui`) carry it
([`Cargo.toml:1000`](../../Cargo.toml#L1000 "microkernel-driver-ehci"), [`Cargo.toml:1316`](../../Cargo.toml#L1316 "nonos-capsule-driver-ehci")).

## Role

`capsule_driver_ehci` drives an EHCI host controller, the USB 2.0 host of chipsets before xHCI
and of QEMU (`ich9-usb-ehci1`, [`lane_disks.py:49`](../../tools/nonos_qemu/lane_disks.py#L49 "ehci")),
and serves high-speed devices on `driver.ehci0` with the host wire `driver.xhci0` serves
([`usb_hosts.rs:20-21`](../../src/services/registry/usb_hosts.rs#L20-L21 "wire")). Full- and
low-speed devices are handed to the companion host (UHCI or OHCI), whose own capsule serves
them ([`port.rs:46-49`](src/hc/port.rs#L46-L49 "PORT_OWNER")); the class drivers search every
host ([`usb_hosts.rs:22-24`](../../src/services/registry/usb_hosts.rs#L22-L24 "class")).

```text
class driver --NXHC--> driver.ehci0 --MMIO grant, DMA region--> EHCI --> high speed
                                                    |
                                     port owner --> companion (driver.uhci0 / ohci0)
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Explicit non-goals today

No isochronous transfers ([`ops.rs:17-19`](src/wire/ops.rs#L17-L19 "isochronous")), no host
interrupts (it runs with USBINTR at 0, [`start.rs:49`](src/hc/start.rs#L49 "USBINTR")), no suspend,
and no 64-bit addressing: on a 64-bit capable host the upper segment is written 0
([`start.rs:52-53`](src/hc/start.rs#L52-L53 "HCC_64BIT")). Hubs are served: OP_CONFIGURE_HUB (0x21)
marks a slot a hub, and OP_ADDRESS_ROUTED (0x20) addresses a device below one without resetting
the root port ([`ops.rs:38-39`](src/wire/ops.rs#L38-L39 "OP_ADDRESS_ROUTED")). A full- or low-speed
device below a high-speed hub (the rate-matching hub of an Intel PCH, or any USB 2 hub) is
reached by split transactions through the TT of that hub: its QHs carry its speed, the TT hub
address and port, and an interrupt QH completes in micro-frames 2 to 4
([`link.rs:51-61`](src/sched/link.rs#L51-L61 "caps"),
[`qh.rs:47`](src/facts/qh.rs#L47 "CAP_CMASK_SPLIT")).

## Verification

Static gate: `nonos-ci/run-static-checks.sh`
([run-static-checks.sh](../../nonos-ci/run-static-checks.sh)).
Proofs: `(cd userland/ehci_proofs && cargo test --release)`
([ehci_proofs](../ehci_proofs/README.md)). A host run on 2026-12-21 passed 60 tests.
