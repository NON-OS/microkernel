# capsule_driver_ohci: release

This page gives the release target of the driver, its evidence and its checklist.

## Release target

USB keyboards, mice, tablets and storage on VirtualBox and QEMU OHCI,
and on AMD, SiS, NEC and Apple chipsets' USB 1.1 ports.

## Release evidence

`ohci_proofs` on the host (47 tests). Booted on 2026-10-24: QEMU `pci-ohci`
under VT-d, a throwaway-key `standard-dev` image, up for 25 minutes beside
AHCI (`docs/build/feature-inventory.md`, lane E). A `standard` image prints
nothing from its capsules, so no transfer was seen. The first boot, before
`register_grant`, had the 256-byte the grant of BAR refused.

## Release checklist

- Signed as a separate step and added to the features of the image.
- A QEMU `-device pci-ohci -device usb-tablet` boot moving the pointer.
- VirtualBox with USB 1.1 (OHCI) enabled: the tablet found through it.

Hubs are served: OP_CONFIGURE_HUB (0x21) marks a slot a hub, and
OP_ADDRESS_ROUTED (0x20) addresses a full- or low-speed device below one
(no TT: a full-speed hub has none) without resetting the root port. A
the EDs of low-speed device say so, which below a full-speed hub has the
controller send the preamble. Giving such a device back leaves the root
port, and the hub, up.
