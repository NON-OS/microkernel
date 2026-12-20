# capsule_driver_virtio_gpu

## Role

`capsule_driver_virtio_gpu` is the virtio GPU display-controller capsule. It
owns the PCI device claim, BAR mapping, control-queue DMA, the virtio
initialization sequence, and the display behind `driver.virtio_gpu0`, which
it serves on the display wire (`nonos_gfx_wire`, through `nonos_gfx_serve`)
like every other G display driver since G-77.

```text
compositor (the only sender the kernel admits)
        |
        v
driver.virtio_gpu0 -- control queue DMA --> virtio-gpu device
        |
        |-- primaries: anonymous pages registered and shared as surfaces
        `-- per output: a surface of its own (DMA + a 2D resource) on its scanout
```

The capsule is not a compositor, window manager, renderer, toolkit, or input
router. It answers the wire CAPS, MODES, STATE, SURFACE, FLUSH, MODE_SET
and RETIRE; all desktop policy stays in the compositor.

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state and rules](docs/runtime.md)
- [The release gates and the real bring-up checklist](docs/release.md)

## Explicit non-goals today

This slice does not implement a compositor, 3D acceleration (the virgl probe
only logs whether the host could), Venus, Wayland, font rendering, app
surfaces, input routing, cursor policy, or window management.

## Verification

- Build: `make -B nonos-mk-driver-virtio-gpu`
- Kernel profile: `cargo check --no-default-features --features
  microkernel-driver-virtio-gpu`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Handbook: [drivers](../../docs/drivers/README.md),
  [compositor](../../docs/using/desktop.md).
