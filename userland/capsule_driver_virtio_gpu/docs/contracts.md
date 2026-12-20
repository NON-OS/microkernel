# capsule_driver_virtio_gpu: contracts and authority

What the driver needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

The manifest grants `IPC`, `Memory`, `GraphicsSurfaceCreate`, `Driver`,
`DeviceEnum`, `Mmio` and `Dma`, and no `Pio`: both virtio layouts are
reached through a memory BAR (`userland/nonos_virtio`):

```text
CAPSULE_REQUIRED_CAPS = 0xB9018
CAPSULE_OPTIONAL_CAPS = 0x100
```

The optional bit is `Debug`, which only a `capsule-serial-debug` build grants.
`GraphicsSurfaceCreate` admits `MkSurfaceRegister` and `MkSurfaceShare`, which
publish each primary as a surface. `Pio` is no longer used: it served
only the legacy transport, which is gone; the bit can leave the manifest at
its next signing.

The capsule reaches hardware only through `MkDeviceList`, `MkDeviceClaim`,
`MkPciConfigRead`/`MkPciConfigWrite`, `MkMmioMap` and `MkDmaMap`; it polls and
binds no interrupt, so the manifest holds no `Irq`. It never unmaps a DMA
grant itself: `MkDeviceRelease` takes them back once bus mastering is off. The kernel brokers
grants, routes IPC, validates the signed manifest, and tears grants down on
exit. It does not
interpret GPU resources, scanout policy, composition, cursor policy, or window
ownership.

Only the compositor may send to `driver.virtio_gpu0`: the kernel holds the
endpoint to it (`src/services/registry/held.rs`), by name and by pid. The
the owner of wire server is the last pid to ask SURFACE: a restarted compositor.

## Interface contract

The display wire (`nonos_gfx_wire`), served by `nonos_gfx_serve`:

| Operation | What virtio-gpu answers |
|---|---|
| `CAPS` | kind 1 (VIRTIO_GPU), one output per enabled scanout (at most 4), `MODE_SET \| MODE_RANGE \| HINTS`, sides to 4096, surface budget one display grant (32 MiB) |
| `MODES` | the wanted size of the host (preferred), then output 0 EDID modes, then the size shown; none whose surface would not fit one display grant |
| `STATE` | the size shown and the wanted size of the host: scanning out; dark (no flags) while the host has the scanout off; LOST once it is back, while the wire server shows the primary on it again. A raised display event is read first (and on every turn of the receive loop) |
| `SURFACE`, `FLUSH`, `MODE_SET`, `RETIRE` | as the wire defines. A flush copies into the surface of the output, sends the rectangles to the host and flushes them. A mode set makes the new surface, loads it whole, and only then sets it on the scanout |
| `CURSOR` | `ENOSYS`: no cursor plane yet |

While the host has the scanout of an output off, its FLUSH sends nothing and
its MODE_SET answers `EAGAIN`; the scanout is let go of and its surface
kept ([`src/display/plug.rs`](../src/display/plug.rs)). A display event that changes an output (off,
back, or a new wanted size) is told to the compositor at once with
`OUTPUT_NOTICE` (`OUTPUTS_CHANGED`). Only scanouts taken at bring-up are
outputs: one the host turns on for the first time later is not driven.

A frame from sender 0 is a DGON: one naming this device ends the driver.
The driver private ops (`OP_HEALTHCHECK`, `OP_GET_PRIMARY_SURFACE` and
the rest) were retired with the legacy client in G-77; the control queue
state shows on the wire as the STATE of each output (below, Failure model).

## Authority

The capsule may claim the virtio GPU PCI device, map the virtio 1.0 structures
its capabilities place in a memory BAR, allocate broker-owned DMA for control
queue 0 and for the surface of each output, and register and share the
primaries' pages as surfaces. It binds
no interrupt. It has no framebuffer MMIO grant, no compositor authority, no
input authority, and no filesystem or network authority.

## Privacy and persistence

The capsule stores no windows, screenshots, pointer paths, keystrokes, or
display history. The surface of each output holds the last frame flushed; it is a
DMA grant, revoked on exit and zeroed by the broker before reuse. When the project falls silent, the server zeroes the primaries and flushes them, so the
surface and the copy of the host hold none of its frame; a new owner is handed
primaries from zeroed pages. Runtime
state is otherwise grant ids, queue addresses, the heads (each output
scanout, surface and the host wanted size), and surfaces in limbo.
