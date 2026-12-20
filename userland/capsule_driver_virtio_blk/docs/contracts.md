# capsule_driver_virtio_blk: contracts and authority

What the driver needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

The capsule uses brokered hardware authority:

- `MkDeviceList` locates the virtio block device.
- `MkDeviceClaim` owns the device claim.
- `MkPioGrant` takes the legacy of a transitional disk I/O BAR, or `MkMmioMap`
  maps its register window (legacy MMIO, or the modern structures).
- `MkIrqBind` binds the INTx line, or one MSI-X vector when that fails;
  `MkIrqWait` and `MkIrqAck` wait on it in slices, with a used-ring check
  after each ([`src/io/wait.rs`](../src/io/wait.rs), [`src/io/slice.rs`](../src/io/slice.rs)).
- `MkDmaMap` and `MkDmaUnmap` allocate queue, request, and data buffers.
- `MkIpcRecv` and `MkIpcSend` serve `driver.virtio_blk0` on
  `service:4202:driver.virtio_blk0`.

The kernel starts one instance per virtio-blk function, up to four, in the
order the broker lists them (`src/hardware/virtio_blk_capsule/instances.rs`).
Instance `n` after the first gets `--nonos-blk-instance=n` in argv, drives
the `n`th function, serves `driver.virtio_blk<n>` and answers the kernel on
its own reply endpoint ([`src/protocol/instance.rs`](../src/protocol/instance.rs)), all declared in
`Capsule.mk`. `OP_SERIAL` answers the disk serial from a GET_ID request,
which the kernel reads to find the package drive (serial `NONOS-PACKAGES`).

The kernel never embeds block-device policy. It validates capabilities,
mediates grants, routes IPC, and tears grants down on exit.

The driver guards the medium itself ([`src/server/acl.rs`](../src/server/acl.rs)): every op but the
health check answers only the kernel client (sender pid 0) or a sender
the kernel says holds `StoreWrite`, asked with `MkCapCheck` on every request.
Reads are held to the same rule as writes.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_CAPACITY` | sector capacity | 8-byte capacity |
| `OP_READ_BLOCKS` | read sectors into reply payload | status plus bytes |
| `OP_WRITE_BLOCKS` | write sectors from request payload | status word |
| `OP_FLUSH` | force device flush | status word |

## Authority

The manifest grants `CoreExec`, `IPC`, `Memory`, `Driver`, `DeviceEnum`,
`Mmio`, `Irq`, `Dma` and `Pio` (`CAPSULE_REQUIRED_CAPS = 0x1F8019`). It has no filesystem,
partition, crypto, admin, or raw physical-memory authority, and `Debug` only as the
optional `0x100` that a `capsule-serial-debug` build grants.

```text
allowed:   virtio block claim, MMIO or PIO registers, IRQ, DMA queue, sector IPC
forbidden: filesystem parsing, partition ownership, writeback cache, LUKS
```

## Privacy and persistence

Sector payloads pass through broker DMA buffers for the active request. The
capsule does not persist a cache, inspect filesystem semantics, index file
contents, or keep block data after reply completion.
