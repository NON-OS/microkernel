# capsule_driver_bga

Status: wired, in `microkernel-full-gui`; trust set committed.
The kernel mirror (`src/hardware/bga_capsule`) embeds and spawns it under
`nonos-capsule-driver-bga` when the inventory sees `DisplayBga`, and the
compositor finds it after `driver.virtio_gpu0`. It joins
`microkernel-full-gui` (the image `make` builds) with its owner certificate
in the 0.9.3 seal (see the release checklist); until then it is in
`scripts/baselines/display_profiles.txt`.

## Role

Bochs Graphics Adapter (QEMU stdvga 1234:1111, bochs-display) display
driver, serving the display wire (NVGP v1, PLAN-coverage section 12) on
`nonos_gfx_serve` as `driver.bga0`. The compositor looks it up after
`driver.virtio_gpu0` and before GOP. It keeps the mode firmware left until
the compositor asks for another, so it no longer destroys the firmware
scanout that kept `DisplayBga` undispatched
(`src/hardware/inventory/driver.rs`). Its trust artifacts (`Capsule.mk`)
are sealed with the 0.9.3 batch. The adapter
scans out its video memory and has no DMA, so the compositor draws in
primaries of ordinary memory the driver shares, and each flush copies the
damaged rectangles into video memory.

## Parts

- [Contracts, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures and operating rules](docs/lifecycle.md)
- [Release target, evidence, checklists and verification](docs/release.md)
