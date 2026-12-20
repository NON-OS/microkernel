# capsule_driver_ohci

Status: wired and signed. The kernel mirror (`src/hardware/ohci_capsule`)
embeds and spawns it under `nonos-capsule-driver-ohci` (the
`microkernel-driver-ohci` build) when the inventory sees `UsbOhci`, a
function of class 0Ch, subclass 03h, interface 10h. `driver.ohci0` is held
to the USB class drivers. Its trust set is in `nonos-data/trust/capsules`,
and the Standard image carries it (`microkernel-full-gui`).

## Role

`capsule_driver_ohci` drives an OpenHCI host controller, the USB 1.1 host
of AMD, SiS, NEC and Apple chipsets and of VirtualBox (106b:003f) and
QEMU `pci-ohci`, and serves on `driver.ohci0` the host wire
`driver.xhci0` serves. The class drivers find it through
`src/services/registry/usb_hosts.rs` and use it unchanged.

```text
class driver --NXHC--> driver.ohci0 --MMIO grant, DMA region--> OHCI --> devices
```

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [The implemented surface, the wire format, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist](docs/release.md)

## Explicit non-goals today

No isochronous TDs, no interrupts, no suspend, no EHCI companion
hand-off (that is that of EHCI).

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/ohci_proofs && cargo test --release)`.
