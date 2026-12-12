# Driver Broker ABI

The driver broker ABI is the kernel boundary a driver capsule uses to find a
device, claim it, and take the narrow hardware grants it needs to drive it:
MMIO windows, interrupts, DMA buffers, PCI configuration access and, on
x86_64, port I/O. It is not a general physical-memory API and it is not a
kernel driver framework: the kernel validates and records every grant, and the
driver logic lives in the capsule.

Every call below is a microkernel syscall routed by
`src/syscall/microkernel/dispatch/route.rs` to the arm named in the section
of the call. Arguments are given in register order, `a0` to `a5` (on x86_64
`rdi, rsi, rdx, r10, r8, r9`, as `abi/syscalls.toml [wire]` publishes them). A
call returns a non-negative value on success and a negative errno on failure.
The `nonos_libc` wrapper of each call is named beside it
(`userland/libc/src/broker/`). A grant comes back in a record the caller
passes: `MmioMapOut` from `MkMmioMap`
([`userland/libc/src/broker/types/mmio.rs:19`](../../userland/libc/src/broker/types/mmio.rs#L19 "MmioMapOut")),
`IrqBindOut` from `MkIrqBind`
([`userland/libc/src/broker/types/irq.rs:19`](../../userland/libc/src/broker/types/irq.rs#L19 "IrqBindOut")), and
`DmaMapOut` from `MkDmaMap`
([`userland/libc/src/broker/types/dma.rs:19`](../../userland/libc/src/broker/types/dma.rs#L19 "DmaMapOut")),
each with its `grant_id`. `MkIrqPoll` fills `IrqPollOut`
([`userland/libc/src/broker/types/irq.rs:26`](../../userland/libc/src/broker/types/irq.rs#L26 "IrqPollOut")),
a poll result of `seq` and `overflow` that holds no grant.

## Authority model

Each call passes two checks. The syscall contract first asks the capability
token of the caller for the bit of the call (`src/syscall/contract/cap_table/mk_device.rs`);
a caller without it gets `EPERM` before any handler runs. The handler then
checks device ownership: a call on a device must come from the pid that holds
the claim on the device and must name the current epoch of the claim, and a call on a
grant must come from the pid that holds the grant.

| Capability | Gate | Calls |
|---|---|---|
| `DeviceEnum` | `can_device_enum` | `MkDeviceList` |
| `Driver` | `can_driver` | `MkDeviceClaim`, `MkDeviceRelease`, `MkPciConfigRead`, `MkPciConfigWrite` |
| `Mmio` | `can_mmio` | `MkMmioMap`, `MkMmioUnmap` |
| `Irq` | `can_irq` | `MkIrqBind`, `MkIrqUnbind`, `MkIrqAck`, `MkIrqPoll`, `MkIrqWait` |
| `Dma` | `can_dma` | `MkDmaMap`, `MkDmaUnmap`; with `GraphicsSurfaceMap`, `MkDmaImportSurface`, `MkDmaUnimportSurface` |
| `Pio` | `can_pio` | `MkPioGrant`, `MkPioRead`, `MkPioWrite`, `MkPioRelease` |

Each gate also admits `Admin`
(`src/capabilities/token/types/authority_broker.rs`, `authority_admin.rs`).
The two PCI configuration handlers ask for `Driver` itself as well, so an
`Admin` token without `Driver` is refused there with `EPERM`
(`src/syscall/microkernel/pci/config.rs`).

## Pages

- [Device records and claims](driver-broker-records.md): The records `MkDeviceList` returns and the claim lifecycle.
- [MMIO and IRQ grants](driver-broker-mmio-irq.md): MMIO windows and interrupt grants.
- [DMA grants and surface imports](driver-broker-dma.md): DMA buffers and direct scanout imports.
- [PCI configuration and port I/O](driver-broker-pci-pio.md): PCI configuration access and x86_64 port I/O.
- [Errors, invariants and debugging](driver-broker-errors.md): Errors, the security invariants, what the broker does not do, debugging, and the source map.

## Related

- [abi/driver_broker_abi.md](../../abi/driver_broker_abi.md): the compact
  record, class and error reference beside `abi/syscalls.toml`.
- [Broker](broker.md): the fuller narrative of the same surface, with the
  constant tables.
- [Syscalls](syscalls.md) and [Capabilities](capabilities.md): the tag of every call
  and gate.
- [The broker API for drivers](../drivers/broker-api.md) and
  [Writing a driver](../drivers/writing-a-driver.md).
- [IOMMU](../kernel/iommu.md): the domains a claim attaches to.
