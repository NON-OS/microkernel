# capsule_driver_nvme: contracts, authority and privacy

What `capsule_driver_nvme` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_nvme](../README.md).

## Microkernel contract

The capsule uses the microkernel as mechanism, not as an NVMe driver:

- `MkDeviceList` finds PCI class `0x010802`.
- `MkDeviceClaim` owns the controller claim and claim epoch.
- `MkPciConfigWrite` sets Memory Space, Bus Master and Interrupt Disable
  through the broker, the three Command bits its allowlist lets a driver set.
- `MkMmioMap` maps BAR0 controller registers.
- `MkIrqBind`, `MkIrqWait`, `MkIrqPoll`, and `MkIrqAck` own the MSI-X
  interrupt path.
- `MkDmaMap` allocates admin queue, IO queue, PRP, identify, health, and
  sector data DMA. `MkDmaUnmap` gives back only host memory buffer pieces the
  controller never took; `MkDeviceRelease` drains the rest.
- `MkIpcRecv` and `MkIpcSend` serve `driver.nvme0` on
  `service:4220:driver.nvme0`.

The kernel never embeds NVMe opcodes, queue policy, namespace interpretation,
or block I/O. It validates the token, grants resources, routes IPC, and
revokes every grant on exit.

The driver guards the medium itself ([`src/server/medium.rs`](../src/server/medium.rs)): every op but the
health check answers only the block client of the kernel (sender pid 0) or a
sender the kernel says holds `StoreWrite`, asked with `MkCapCheck` on every
request. The power-off and the read at a lent IOVA (`OP_READ_AT`) answer the
kernel alone.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_CONTROLLER_INFO` | BAR/register and setup snapshot | 52-byte controller record |
| `OP_IDENTIFY_CONTROLLER` | selected Identify Controller fields | 88-byte identity record |
| `OP_IDENTIFY_NAMESPACE` | selected Identify Namespace fields for the served namespace | 36-byte namespace record |
| `OP_SMART_HEALTH` | selected Get Log Page SMART / health fields | 177-byte health record |
| `OP_CAPACITY` | served namespace capacity | status plus LBA count |
| `OP_READ_BLOCKS` | read LBAs from the served namespace | status plus LBA bytes |
| `OP_WRITE_BLOCKS` | write LBAs to the served namespace | status word |
| `OP_FLUSH` | flush the served namespace | status word |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Irq`,
and `Dma` (`CAPSULE_REQUIRED_CAPS = 0xF8018`). It has no filesystem, storage
policy, admin, debug, network, or raw physical-memory authority.

```text
allowed:   PCI claim, BAR0 registers, MSI-X, broker DMA, IPC
forbidden: filesystem policy, partition policy, raw physmem, kernel drivers
```

## Privacy and persistence

The capsule reads and writes sector payloads only for explicit block protocol
requests. It does not parse partitions, mount filesystems, cache disk payloads,
or persist metadata. Queue memory and data buffers are broker DMA grants and
are revoked when the capsule exits.
