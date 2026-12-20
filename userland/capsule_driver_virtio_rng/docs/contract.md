# capsule_driver_virtio_rng: contracts and authority

What the capsule asks of the microkernel, the interface it serves, its
authority, and what it keeps.

## Microkernel contract

The capsule is a normal signed user process:

- `MkDeviceList` discovers the virtio RNG device record.
- `MkDeviceClaim` gives this process the device claim.
- `MkPioGrant` takes the legacy of a transitional device I/O BAR, or `MkMmioMap`
  maps its register window (legacy MMIO, or the modern structures).
- Completions are polled: `setup::pci` turns the legacy INTx line off and no
  interrupt is bound, so the manifest holds no `Irq`.
- `MkDmaMap` allocates the virtqueue and entropy buffers. The driver never
  unmaps them itself: `MkDeviceRelease` takes them back once bus mastering
  is off.
- `MkIpcRecv` and `MkIpcSend` serve `driver.virtio_rng` on
  `service:4200:driver.virtio_rng`.

The kernel owns scheduling, address-space isolation, capability checks, and
grant revocation. It does not provide user-facing entropy policy from inside
the kernel.

No capsule may send to `driver.virtio_rng`: the kernel holds the endpoint to an
empty list (`src/services/registry/held.rs`), so only the sends of the kernel
reach it. The client of the kernel mirror (`src/hardware/virtio_rng_capsule`) has
`fill_random` and `healthcheck`, but at this commit nothing in the kernel calls
them: the entropy code of the kernel reads its own in-kernel virtio-rng driver
(`src/drivers/virtio_rng`), which drives the same PCI function outside the
broker.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_FILL_RANDOM` | fill caller buffer from virtio entropy | status plus bytes |
| `OP_HEALTHCHECK` | server liveness | status word |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`
and `Pio` (`CAPSULE_REQUIRED_CAPS = 0x1B8018`); the driver polls, so no `Irq`. It has no filesystem, network,
graphics, admin, debug, or raw kernel-memory authority.

```text
allowed:   one virtio RNG claim, MMIO or PIO registers, DMA queue, IPC
forbidden: persistent storage, crypto policy, admin control, packet IO
```

## Privacy and persistence

Entropy bytes are sensitive and short-lived. The capsule does not persist
samples, write logs, expose device state to unrelated capsules, or keep a
long-term entropy pool. The DMA buffer is emptied before each request and
again once its bytes are copied out, and the reply buffer once the reply is
sent, so no output stays in the capsule after it is delivered. DMA memory is
revoked on exit.
