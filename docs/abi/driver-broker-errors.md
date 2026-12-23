# Driver Broker ABI: Errors, invariants and debugging

Part of the [Driver Broker ABI](driver_broker_abi.md).

## Errors

| Errno | Value | Returned when |
|---|---|---|
| `EPERM` | [-1](../../src/syscall/microkernel/errnos.rs#L22 "ERRNO_PERM") | the capability gate refused the call; the caller does not hold the claim or the grant; an MMIO request would map an MSI-X table or PBA; the IOMMU would not take the device at claim time; the device is outside the scope of the capsule; a Command write would turn on Bus Master without `Dma` or Memory Space without `Mmio` |
| `EAGAIN` | [-11](../../src/syscall/microkernel/errnos.rs#L29 "ERRNO_AGAIN") | `MkDeviceClaim` while the device is still being reset ([`src/syscall/microkernel/device_errno.rs:34`](../../src/syscall/microkernel/device_errno.rs#L34 "Resetting")) |
| `ENOMEM` | [-12](../../src/syscall/microkernel/errnos.rs#L30 "ERRNO_NOMEM") | no free broker vector, no user VA left, no frames for a DMA map, or the page tables could not be written |
| `EACCES` | [-13](../../src/syscall/microkernel/errnos.rs#L31 "ERRNO_ACCES") | an MMIO or port I/O window firmware reserves ([`src/syscall/microkernel/mmio/errno_map.rs:42`](../../src/syscall/microkernel/mmio/errno_map.rs#L42 "FirmwareReserved"), [`src/syscall/microkernel/pio/errno.rs:41`](../../src/syscall/microkernel/pio/errno.rs#L41 "FirmwareReserved")) |
| `EFAULT` | [-14](../../src/syscall/microkernel/errnos.rs#L32 "ERRNO_FAULT") | an output pointer is null or not writable, or the result could not be copied out (the grant is then rolled back) |
| `EBUSY` | [-16](../../src/syscall/microkernel/errnos.rs#L33 "ERRNO_BUSY") | `MkDeviceClaim` on a claimed device; `MkIrqBind` on a line already bound; `MkPioGrant` on a port window another grant holds |
| `ENODEV` | [-19](../../src/syscall/microkernel/errnos.rs#L36 "ERRNO_NODEV") | an unknown device id; `MkDeviceRelease` of a device nobody holds; an interrupt or configuration access the platform could not carry out; `MkDmaImportSurface` on a device no IOMMU confines |
| `EINVAL` | [-22](../../src/syscall/microkernel/errnos.rs#L37 "ERRNO_INVAL") | a bad BAR index, range, length, alignment, width, offset or argument too wide for its field; an unknown grant id; a configuration write outside the allowlist |
| `ENOSPC` | [-28](../../src/syscall/microkernel/errnos.rs#L42 "ERRNO_NOSPC") | a ninth surface import by one holder |
| `ERANGE` | [`src/syscall/microkernel/errnos.rs:48`](../../src/syscall/microkernel/errnos.rs#L48 "ERRNO_RANGE") | a `DMA_MAP_DMA32` map whose device address would not fit below 4 GiB |
| `ENOSYS` | [`src/syscall/microkernel/errnos.rs:49`](../../src/syscall/microkernel/errnos.rs#L49 "ERRNO_NOSYS") | a port I/O call on an architecture without port I/O |
| `ENOTSUP` | [`src/syscall/microkernel/errnos.rs:52`](../../src/syscall/microkernel/errnos.rs#L52 "ERRNO_NOTSUP") | an unknown flag bit, or two flags that exclude each other; `MkPioGrant` on a BAR that is not a port I/O BAR |
| `ESTALE` | [`src/syscall/microkernel/errnos.rs:60`](../../src/syscall/microkernel/errnos.rs#L60 "ERRNO_STALE") | the epoch named is not the current epoch of the claim |

The mappings are in [`src/syscall/microkernel/device_errno.rs:26-36`](../../src/syscall/microkernel/device_errno.rs#L26-L36 "claim_errno"), [`src/syscall/microkernel/mmio/errno_map.rs:25`](../../src/syscall/microkernel/mmio/errno_map.rs#L25 "errno_for"),
[`src/syscall/microkernel/irq/errno_map.rs:26`](../../src/syscall/microkernel/irq/errno_map.rs#L26 "bind_errno"), [`src/syscall/microkernel/dma/errno.rs:24`](../../src/syscall/microkernel/dma/errno.rs#L24 "errno_for"), [`src/syscall/microkernel/dma/import.rs:71`](../../src/syscall/microkernel/dma/import.rs#L71 "DmaImportError"),
[`src/syscall/microkernel/pci/errno.rs:31`](../../src/syscall/microkernel/pci/errno.rs#L31 "write_errno") and [`src/syscall/microkernel/pio/errno.rs:27`](../../src/syscall/microkernel/pio/errno.rs#L27 "errno_for").

## Security invariants

- No broker call grants access without both the capability ([`src/syscall/contract/cap_table/mk_device.rs:24-43`](../../src/syscall/contract/cap_table/mk_device.rs#L24-L43 "can_driver")) and current device
  ownership.
- Grants are scoped to one owner process and one claim epoch, and are dropped
  when the claim is released or the process exits ([`src/hardware/broker/give_back.rs:28-36`](../../src/hardware/broker/give_back.rs#L28-L36 "give_back"), [`src/process/exit/devices.rs:45-50`](../../src/process/exit/devices.rs#L45-L50 "claims_exit_begin")).
- MMIO grants stay inside the BARs of the claimed device and never map an MSI-X
  table or PBA ([`src/hardware/broker/mmio/window.rs:32-37`](../../src/hardware/broker/mmio/window.rs#L32-L37 "MSI-X")).
- IRQ grants are polled, acknowledged, waited on and released by grant id, by
  their holder only ([`src/hardware/broker/irq/release/ack.rs:29-31`](../../src/hardware/broker/irq/release/ack.rs#L29-L31 "NotHolder")).
- DMA grants are zeroed kernel allocations, bounded by device class, and are
  taken from the device before their frames are freed ([`src/hardware/broker/dma/map/alloc.rs:57`](../../src/hardware/broker/dma/map/alloc.rs#L57 "zero_run"), [`src/hardware/broker/dma/limits.rs:31`](../../src/hardware/broker/dma/limits.rs#L31 "dma_page_limit_for_class"), [`src/hardware/broker/dma/teardown.rs:33`](../../src/hardware/broker/dma/teardown.rs#L33 "confine")).
- PCI configuration writes are limited to an allowlist of bits ([`src/hardware/broker/pci/allowlist.rs:38`](../../src/hardware/broker/pci/allowlist.rs#L38 "validate")).
- Port I/O grants are x86_64-only and range checked, with the claim re-checked,
  on every access ([`src/hardware/broker/pio/access/resolve.rs:33-42`](../../src/hardware/broker/pio/access/resolve.rs#L33-L42 "StaleEpoch")).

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
the device is outside the scope of the capsule, is the firmware flash, or the IOMMU would not take it ([`src/syscall/microkernel/device_errno.rs:32-33`](../../src/syscall/microkernel/device_errno.rs#L32-L33 "Unconfined")).

Once claimed, `EPERM` on a grant call has two causes that look identical from
the return value: the manifest of the capsule did not declare the capability the
call needs (`Mmio` for a map, `Irq` for a bind or poll, `Dma` for a DMA map; [`src/syscall/contract/cap_table/mk_device.rs:26-32`](../../src/syscall/contract/cap_table/mk_device.rs#L26-L32 "can_mmio")),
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
src/syscall/microkernel/device.rs  MkDeviceClaim, MkDeviceRelease (MkDeviceList in device_list.rs)
src/syscall/microkernel/mmio/      MkMmioMap, MkMmioUnmap, MmioMapOut
src/syscall/microkernel/irq/       MkIrqBind/Poll/Ack/Wait/Unbind, IrqBindOut, IrqPollOut
src/syscall/microkernel/dma/       MkDmaMap, MkDmaUnmap, DmaMapOut, surface imports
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

The entry points: [`src/syscall/microkernel/device.rs:30`](../../src/syscall/microkernel/device.rs#L30 "sys_device_claim"), [`src/syscall/microkernel/device_list.rs:28`](../../src/syscall/microkernel/device_list.rs#L28 "sys_device_list"), [`src/syscall/microkernel/mmio/map.rs:42`](../../src/syscall/microkernel/mmio/map.rs#L42 "sys_mmio_map"),
[`src/syscall/microkernel/irq/bind.rs:31`](../../src/syscall/microkernel/irq/bind.rs#L31 "sys_irq_bind"), [`src/syscall/microkernel/dma/map.rs:43`](../../src/syscall/microkernel/dma/map.rs#L43 "sys_dma_map"), [`src/syscall/microkernel/pio/grant.rs:42`](../../src/syscall/microkernel/pio/grant.rs#L42 "sys_pio_grant"), [`src/hardware/broker/class.rs:22`](../../src/hardware/broker/class.rs#L22 "ids").
