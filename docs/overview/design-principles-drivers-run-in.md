# Design principles: Drivers run in ring 3

Part of [Design principles](design-principles.md).

## Drivers run in ring 3

A device driver is a capsule like any other, with no more reach than its bits
allow. It touches its device only through the [hardware
broker](glossary-hardware-broker.md#hardware-broker): claiming a device needs Driver, mapping
its registers needs Mmio, and a DMA buffer needs Dma (`MkDeviceClaim`,
`MkMmioMap` and `MkDmaMap` in
[`src/syscall/contract/cap_table/mk_device.rs:32-39`](../../src/syscall/contract/cap_table/mk_device.rs#L32-L39 "MkDmaMap")). On Intel VT-d machines the
[IOMMU](glossary-hardware-broker.md#iommu) confines device DMA: each PCI device a driver claims
moves into the domain of that driver capsule itself, which maps only the buffers granted
to it, and a claim the unit in service cannot confine is refused (`attach` in
[`src/hardware/broker/confine/attach.rs:30-81`](../../src/hardware/broker/confine/attach.rs#L30-L81 "attach")). A driver that crashes ends as a
process, and the process teardown releases its claims and grants on the way out
(`release_all_for_pid` in `src/process/exit/teardown.rs:51-55`).

Of device code, the kernel keeps PCI enumeration for its own boot (`scan_and_collect_safe`
in [`src/drivers/pci/manager/global.rs:49`](../../src/drivers/pci/manager/global.rs#L49 "scan_and_collect_safe")), plus the interrupt controllers, the timers and
the TPM. It drives no RNG device.

The limits: every device a capsule claims shares its one domain, so each can
reach the buffers granted for the others (`map` in
`src/hardware/broker/confine/map.rs`). With no remapping unit in service, or
none that remaps interrupts, a claim is refused, unless the kernel is built with
a development opt-in that a release refuses (`verdict` in
`src/hardware/broker/confine/decide.rs`). A device found at boot that no driver
claims is blocked, but for the memory firmware reserved for it (the [identity
domain](glossary-hardware-broker.md#identity-domain) entry says which), and a device with no
PCI requester id gets no domain (`pci_address` in
`src/hardware/broker/confine/table.rs`).
