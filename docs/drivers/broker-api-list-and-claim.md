# Broker API: List and claim

Part of [Broker API](broker-api.md).

## List and claim

`mk_device_list(class, buf, count)` asks for one class, or every record with
class 0, through `list_by_class` ([`src/hardware/broker/table/list.rs:35-40`](../../src/hardware/broker/table/list.rs#L35-L40 "list_by_class")).
`sys_device_list` returns the number of records when `count` is 0 and copies at
most `count` records otherwise ([`src/syscall/microkernel/device_list.rs:28-53`](../../src/syscall/microkernel/device_list.rs#L28-L53 "sys_device_list")). Most
drivers in the tree pass a buffer of 128 records, as the virtio-rng `MAX_DEVICES`
does; the device list holds ACPI and fabricated records as well as PCI functions
(`userland/capsule_driver_virtio_rng/src/discover/find.rs:22-24`).

`mk_device_claim(device_id)` returns the [claim
epoch](../overview/glossary-claim-epoch.md#claim-epoch) or a negative errno, and
`sys_device_claim` answers -19 for an unknown device, -16 when another process
holds it and -1 when the device cannot be confined
([`src/syscall/microkernel/device.rs:30-45`](../../src/syscall/microkernel/device.rs#L30-L45 "sys_device_claim")). The broker `claim` does four
things in order ([`src/hardware/broker/claim/claim.rs:26-48`](../../src/hardware/broker/claim/claim.rs#L26-L48 "claim")):

1. It refuses a device someone already holds and records the caller with a fresh
   epoch.
2. It attaches a PCI device to the [IOMMU
   domain](../overview/glossary-hardware-broker.md#iommu-domain) of the caller through `attach`. A
   record with no PCI address, such as the PS/2 or an ACPI I2C record, is confined
   through its `iommus` when the firmware description names them, and otherwise
   gets no domain unless `verdict` refuses it
   ([`src/hardware/broker/confine/attach.rs:35-47`](../../src/hardware/broker/confine/attach.rs#L35-L47 "attach_as")).
3. It brings a PCI function to power state D0 with `power_on_device`, because
   firmware may leave an LPSS function in D3 with its registers dead
   (`src/hardware/broker/power.rs:23-33`).
4. It clears Enable No Snoop in the PCIe Device Control register with
   `snoop_every_request`, so every DMA request snoops the CPU caches, and logs
   whether the bit stayed off ([`src/hardware/broker/claim/no_snoop.rs:33-52`](../../src/hardware/broker/claim/no_snoop.rs#L33-L52 "snoop_every_request")).

A PCI device that no remapping unit in service covers cannot be confined, and
the claim goes ahead without a domain. `attach` asks `translates` first, and
when the answer is no it logs `unconfined: no remapping unit in service covers
it, reaches all memory` and lets the claim through, but only in a kernel built
with `nonos-dev-unconfined-dma`; otherwise the claim is refused
(`src/hardware/broker/confine/decide.rs`, `verdict`). That is every device on a
machine with no unit in service, and a device outside the scope of every unit (see
[Platform](platform-vt-d-and.md#vt-d-and-amd-vi)). A claim is refused as well where
interrupts are not remapped (`src/hardware/broker/confine/interrupts.rs`). Any
other attach failure refuses the claim.

Every later call on the device carries the epoch, and calls on a grant name the
grant id. A call with an old epoch fails with -116, `ERRNO_STALE`
([`src/syscall/microkernel/errnos.rs:57`](../../src/syscall/microkernel/errnos.rs#L57 "ERRNO_INPROGRESS")).
