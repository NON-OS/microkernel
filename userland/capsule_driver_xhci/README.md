# capsule_driver_xhci

## Role

`capsule_driver_xhci` is the USB 3 host-controller capsule. It owns xHCI
controller bring-up, controller rings, event processing, port status, and the
controller-owned slot lifecycle used by USB enumeration. USB class policy
belongs to separate HID, storage, audio, network, and hub capsules above it.

```text
driver.usb_hid0, usb_msc0, usb_audio0, USB NICs (the senders the kernel admits)
    |
    | controller service IPC
    v
driver.xhci0 -- MMIO / MSI-X or MSI / DMA broker grants --> xHCI controller
    |
    +-- command ring
    `-- event ring / ERST
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/runtime.md)
- [The wire, state, operating rules and release](docs/release.md)
- [Real hardware bring-up, and what is not supported](docs/hardware.md)

## Explicit non-goals today

Hub descriptor parsing and port handling, HID reports, USB mass storage, USB
audio, CDC Ethernet, the pacing of an audio stream, and persistent USB
inventory do not live here. They are separate class-capsule
responsibilities above `driver.xhci0`.

## Verification

- Build: `make -B nonos-mk-driver-xhci`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: xHCI must remain MMIO/IRQ/DMA broker-only and must not
  use raw PIO or kernel USB internals.
- Documentation check: this README is required by the driver docs gate.
- Proofs: `(cd userland/xhci_proofs && cargo test --release)`.
- Handbook: [drivers](../../docs/drivers/README.md).
