# capsule_driver_usb_hub: release

This page covers the release target, the release evidence, the release
checklist, the real hardware bring-up checklist, explicit non-goals today,
and verification.

## Release target

Keyboards, mice, sticks, webcams and Bluetooth adapters behind external,
internal and rate-matching hubs, on every USB host.

## Release evidence

`usb_hub_proofs` covers the hub class, the walk, parking and the
virtual-port table. Host lanes in `uhci_proofs`, `ohci_proofs` and
`ehci_proofs` cover the walk and the root-port pass over the dispatch of each driver, with a modelled hub. No boot yet.

## Release checklist

- Signed as a separate step and added to the features of an image.
- A QEMU `-device usb-hub` boot with a keyboard and a stick behind it.

## Real hardware bring-up checklist

- A powered USB 2 hub on an xHCI port with a keyboard and a stick behind
  it: both reached, the stick by `driver.usb_msc0`.
- The same hub on an EHCI port (split transactions through its TT) and on
  a UHCI or OHCI port.
- A laptop internal hub (webcam, Bluetooth, card reader) and an Intel
  PCH rate-matching hub behind its EHCI.

## Explicit non-goals today

The status endpoint of the hub is not read: each pass reads the ports. No hub
power budgeting, no port indicators, no selective suspend, no TT per port
(a multi-TT hub runs single-TT).

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/usb_hub_proofs && cargo test --release)` and the hub
lanes, `(cd userland/uhci_proofs && cargo test --release)`, likewise
`ohci_proofs` and `ehci_proofs`.
Handbook: [USB hubs](../../../docs/drivers/usb/hubs.md).
