# Writing a driver

A [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) from scratch, built step by step on the real `capsule_driver_virtio_rng`, from its [manifest](../overview/glossary-linux-personality.md#manifest) to its [proof crate](../overview/glossary-peer-list.md#proof-crate) and the build.

## What you build

The example drives the virtio entropy device: PCI vendor 0x1AF4, device 0x1005 (transitional) or 0x1044 (modern), as `VIRTIO_RNG_TRANSITIONAL` and `VIRTIO_RNG_MODERN` say ([`userland/capsule_driver_virtio_rng/src/constants/pci.rs:24`](../../userland/capsule_driver_virtio_rng/src/constants/pci.rs#L24 "VIRTIO_RNG_MODERN")). It is small, it maps registers by MMIO or port I/O, it takes two DMA buffers, and it answers two requests, a fill and a health check. It polls and binds no interrupt, so the interrupt step below borrows the virtio-blk code. Read [Broker API](broker-api.md) first for what each call checks.

A new driver adds these pieces. Every path is a copy of the virtio-rng one.

| Piece | Where | What it is |
|---|---|---|
| Crate | `userland/capsule_driver_virtio_rng/` | the `no_std` program |
| Manifest | `userland/capsule_driver_virtio_rng/Capsule.mk` | identity, endpoints, [capability word](../overview/glossary-boot-root-record.md#capability-word) |
| Contract | `userland/capsule_driver_virtio_rng/README.md` | the sections the static checks require |
| [Kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) | `src/hardware/virtio_rng_capsule/` | embed, spawn and the kernel client |
| Spawn | `src/userspace/init/spawn_plan/drivers_virtio_io.rs` | when the kernel starts it |
| Who may send | `src/services/registry/held_table.rs` | the allowed callers of the [endpoint](../overview/glossary-dma-pool.md#endpoint) |
| Proof crate | `userland/virtio_rng_proofs/` | host tests on the shipping source |

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[find_virtio_rng] -->|no device| X[EXIT_ABSENT]
    A --> B[bring_up]
    B -->|seven failures| Y[EXIT_GAVE_UP]
    B --> C[setup::run]
    C --> D[fill]
    D --> E[server::run]
```

The program starts in `_start`: `find_virtio_rng` looks for the device, `bring_up` runs `setup::run` until it succeeds or gives up, a first `fill` checks the device, and `server::run` serves requests for good.

## Parts

- [Steps 1 to 4: the crate, the manifest, finding the device, the start](writing-a-driver-start.md)
- [Steps 5 to 8: one attempt, registers, DMA memory, polling or interrupts](writing-a-driver-io.md)

## See also

- [Drivers](README.md)
- [Broker API](broker-api.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Make targets](../build/make-targets.md)
- [The hardware broker](../kernel/hardware-broker.md)
