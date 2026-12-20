# capsule_driver_uhci: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_uhci`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_uhci](../README.md).

## Wire format

A 20-byte header (magic `NXHC`, version, op, flags, reserved, request id,
payload length), then a 4-byte status and the payload of the op, as driver.xhci0.

## State ownership

The capsule owns the claim, the grants, the schedule and the slot table.
Each slot is the USB address of the device. Devices own their own state.

## Operating rules

Every TD chain is taken back from its queue before the request answers,
so the controller runs nothing the driver is not watching; the polled IN
is the one chain left armed, and a reset or the end of a slot takes it back.

## Release target

USB keyboards, mice, tablets and storage on QEMU and the UHCI of VMware, and
on Intel and VIA chipsets whose only USB 1.1 host it is.

## Release evidence

`uhci_proofs` on the host (36 tests). No boot yet.

## Release checklist

- Signed as a separate step and added to the features of the image.
- A QEMU `-usb -device usb-tablet` boot moving the pointer.

Hubs are served: OP_CONFIGURE_HUB (0x21) marks a slot a hub, and
OP_ADDRESS_ROUTED (0x20) addresses a full- or low-speed device below one
(no TT: a full-speed hub has none) without resetting the root port. A
the TDs of low-speed device say so, which below a full-speed hub has the
controller send the preamble. Giving such a device back leaves the root
port, and the hub, up.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/uhci_proofs && cargo test --release)`.
