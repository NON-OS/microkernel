# capsule_driver_ahci: contracts, authority and lifecycle

What the capsule asks of the microkernel, the interface it serves, its
authority, what it keeps, and how it runs.

## Microkernel contract

The capsule talks to hardware only through the broker:

- `MkDeviceList` locates SATA AHCI controller records.
- `MkDeviceClaim` binds the controller to the process of this capsule.
- `MkMmioMap` maps BAR5, the AHCI ABAR register window.
- `MkIrqBind` binds the INTx line when it can; a refused bind leaves a zero
  grant and changes nothing, since every command completion is polled
  ([`src/setup/irq.rs`](../src/setup/irq.rs)). `MkIrqPoll` and `MkIrqAck` serve a bound line.
- `MkDmaMap` and `MkDmaUnmap` allocate command-list, received-FIS, command
  table, PRDT, and sector data buffers.
- `MkIpcRecv` and `MkIpcSend` serve `driver.ahci0` on
  `service:4216:driver.ahci0`.

The kernel validates the capability token, owns address spaces, owns broker
revocation, and tears grants down on exit. It does not contain SATA command
logic, ATA identify logic, block scheduling, or filesystem policy.

The driver guards the medium itself ([`src/server/medium.rs`](../src/server/medium.rs)): every op but the
health check answers only the block client of the kernel (sender pid 0) or a
sender the kernel says holds `StoreWrite`, asked with `MkCapCheck` on every
request.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_CONTROLLER_INFO` | AHCI global register summary | 24-byte controller record |
| `OP_PORT_LIST` | implemented ports, signatures, and live status | count plus 36-byte entries |
| `OP_CAPACITY` | selected block port capacity | status plus sector count |
| `OP_READ_BLOCKS` | read sectors from selected block port | status plus sector bytes |
| `OP_WRITE_BLOCKS` | write sectors to selected block port | status word |
| `OP_FLUSH` | flush selected block port | status word |
| `OP_IDENTIFY` (8) | the served disk identity | status plus 76-byte record |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Irq`,
and `Dma` (`CAPSULE_REQUIRED_CAPS = 0xf8018`).

```text
allowed:   device enumeration, one device claim, ABAR MMIO, IRQ, DMA, IPC
forbidden: PIO, filesystem, admin, debug, raw kernel memory
```

## Privacy and persistence

The capsule reads and writes sector payloads only for explicit block protocol
requests. It does not parse partitions, mount filesystems, cache disk payloads,
or persist controller state. All broker grants are process-lifetime resources
and are revoked by kernel teardown.

## Runtime lifecycle

The capsule opens and resets every AHCI controller the device list reports,
brings up each port with a link, keeps those whose signature after link-up is an
ATA disk, and reads (never writes) LBA 256 and 131072 for the NONOS store and
plan magics. It serves the first disk carrying either, else the first that came up.
