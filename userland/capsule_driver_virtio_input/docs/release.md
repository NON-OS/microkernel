# capsule_driver_virtio_input: release

This page gives what the driver ships in, its release target, its evidence
and its checklist.

## Current implemented surface

Built in by `nonos-capsule-driver-virtio-input`, carried by `microkernel-driver-virtio-input` and `microkernel-full-gui` ([`Cargo.toml:793-797`](../../../Cargo.toml#L793-L797 "microkernel-driver-virtio-input"), [`Cargo.toml:1274-1304`](../../../Cargo.toml#L1274-L1304 "microkernel-full-gui")).

## Release target

Under QEMU with `-device virtio-tablet-pci`, the pointer follows the host mouse without a grab, and a virtio keyboard types as a PS/2 one does.

## Release evidence

`userland/virtio_input_proofs` includes the shipping constants, DMA map, events, post and queue by path, and replaces only the layout source with a per-thread setting ([`userland/virtio_input_proofs/src/lib.rs:17-33`](../../virtio_input_proofs/src/lib.rs#L17-L33 "shipping source")). It holds the ring over host memory, the event-to-report translation, the post order and the keyboard against the PS/2 tables.

The QEMU lanes add the devices by name: `virtio-tablet` and `virtio-kbd`
(`tools/nonos_qemu/lane_devices.py`); no serial log of such a boot is kept
in the tree.

## Release checklist

- A QEMU `-device virtio-tablet-pci` boot where the pointer follows the
  host mouse without a grab.
- A QEMU `-device virtio-keyboard-pci` boot where typing gives the keys a
  PS/2 keyboard gives under the same layout.
- `virtio_input_proofs` passing in its lane.
