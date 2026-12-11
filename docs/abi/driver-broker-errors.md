# Driver Broker ABI: Errors, invariants and debugging

Part of the [Driver Broker ABI](driver_broker_abi.md).

## Errors

| Errno | Value | Returned when |
|---|---|---|
| `EPERM` | -1 | the capability gate refused the call; the caller does not hold the claim or the grant; an MMIO request would map an MSI-X table or PBA; the IOMMU would not take the device at claim time |
| `ENOMEM` | -12 | no free broker vector, no user VA left, no frames for a DMA map, or the page tables could not be written |
| `EFAULT` | -14 | an output pointer is null or not writable, or the result could not be copied out (the grant is then rolled back) |
| `EBUSY` | -16 | `MkDeviceClaim` on a claimed device; `MkIrqBind` on a line already bound |
| `ENODEV` | -19 | an unknown device id; `MkDeviceRelease` of a device nobody holds; an interrupt or configuration access the platform could not carry out |
| `EINVAL` | -22 | a bad BAR index, range, length, alignment, width, offset or argument too wide for its field; an unknown grant id; a configuration write outside the allowlist |
| `ERANGE` | -34 | a `DMA_MAP_DMA32` map whose device address would not fit below 4 GiB |
| `ENOSYS` | -38 | a port I/O call on an architecture without port I/O |
| `ENOTSUP` | -95 | an unknown flag bit, or two flags that exclude each other; `MkPioGrant` on a BAR that is not a port I/O BAR |
| `ESTALE` | -116 | the epoch named is not the current epoch of the claim |

The mappings are in `src/syscall/microkernel/{device.rs, mmio/errno_map.rs,
irq/errno_map.rs, dma.rs, pci.rs, pio/errno.rs}`.

## Security invariants

- No broker call grants access without both the capability and current device
  ownership.
- Grants are scoped to one owner process and one claim epoch, and are dropped
  when the claim is released or the process exits.
- MMIO grants stay inside the BARs of the claimed device and never map an MSI-X
  table or PBA.
- IRQ grants are polled, acknowledged, waited on and released by grant id, by
  their holder only.
- DMA grants are zeroed kernel allocations, bounded by device class, and are
  taken from the device before their frames are freed.
- PCI configuration writes are limited to an allowlist of bits.
- Port I/O grants are x86_64-only and range checked, with the claim re-checked,
  on every access.

## Non-goals

The broker ABI does not parse device protocols, implement NIC, storage or GPU
drivers in the kernel, persist hardware state, or allow arbitrary physical
memory access. Protocol state belongs in driver capsules and higher service
capsules.

## Debugging a driver against the broker

The claim is where most bring-up problems surface, because every grant call
checks it. `EBUSY` on `MkDeviceClaim` means the device is already claimed:
either two drivers were spawned for the same hardware, or a previous instance
still holds it, which is a spawn-plan question rather than a hardware one.
`ENODEV` means the device id is not in the broker table at all, a discovery
problem one layer down; list with `MkDeviceList` and class 0 to see what the
broker enumerated. `EPERM` on a claim that is not a capability refusal means
the IOMMU would not take the device.

Once claimed, `EPERM` on a grant call has two causes that look identical from
the return value: the manifest of the capsule did not declare the capability the
call needs (`Mmio` for a map, `Irq` for a bind or poll, `Dma` for a DMA map),
or the call named a claim or grant the caller does not hold. `ESTALE` means the
epoch is from an earlier claim of the device. Interrupts that bind cleanly but
never arrive, or arrive once and then stop, are usually an INTx line still
masked: the line is masked after the bind and after each delivery until
`MkIrqAck`, so a driver that polls or waits but never acknowledges sees nothing,
or sees the sequence advance once and then stall. A driver can block on
interrupts with `MkIrqWait` instead of polling; it should treat a 0 return
without a new sequence as a spurious wake and wait again.

## Source map

```text
src/syscall/microkernel/dispatch/{device,mmio,irq,dma,pio,debug,unpack}.rs
                                   the dispatch arms: register to argument
src/syscall/microkernel/device.rs  MkDeviceList, MkDeviceClaim, MkDeviceRelease
src/syscall/microkernel/mmio/      MkMmioMap, MkMmioUnmap, MmioMapOut
src/syscall/microkernel/irq/       MkIrqBind/Poll/Ack/Wait/Unbind, IrqBindOut, IrqPollOut
src/syscall/microkernel/dma.rs     MkDmaMap, MkDmaUnmap, DmaMapOut
src/syscall/microkernel/pci/       MkPciConfigRead, MkPciConfigWrite
src/syscall/microkernel/pio/       MkPioGrant/Read/Write/Release (x86_64), PioGrantOut
src/hardware/broker/claim/         the claim table, the epoch, release and exit cleanup
src/hardware/broker/confine/       the per-capsule IOMMU domain
src/hardware/broker/device/        DeviceRecord, Bar, bus kinds and flags
src/hardware/broker/class.rs       class IDs
src/hardware/broker/mmio/          BAR validation, the MSI-X/PBA exclusion, MMIO grants
src/hardware/broker/irq/           INTx, MSI and MSI-X binding, delivery counters, waits
src/hardware/broker/dma/           allocation, class ceilings, flags, teardown
src/hardware/broker/pci/           the configuration read rules and write allowlist
src/hardware/broker/pio/           port I/O grants and the checked accesses
userland/libc/src/broker/          the mk_* wrappers and the record types
```
