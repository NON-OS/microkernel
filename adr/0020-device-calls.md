# ADR 0020: the device, IOMMU and interrupt calls of the target surface

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It fixes the meaning of the eight device calls, `KDCR`, `KDCW`, `KDBR`, `KDRS`, `KIOA`, `KIOM`, `KIRB` and `KIRA`, on the objects the device authority page already names.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

## Context

The device authority page keeps the mechanism of the broker in the kernel and moves its policy to devmgr: Device, IommuDomain, IrqHandler and PortRange objects, their rights and the order of revocation ([`docs/architecture/10-target-device-authority.md:43-51`](../docs/architecture/10-target-device-authority.md#L43-L51 "Revocation")). The surface page gives the eight calls their arguments ([`docs/architecture/08-target-syscall-surface-calls.md:99-106`](../docs/architecture/08-target-syscall-surface-calls.md#L99-L106 "irq_ack")). This record fixes, call by call, the right each needs and what it refuses, so the first unit can land on the broker as it is.

## What the code does today

1. **Config writes go through one orchestration with a register allow-list** ([`src/hardware/broker/pci/write.rs:29`](../src/hardware/broker/pci/write.rs#L29 "write")).
2. **A BAR mapping never covers the MSI-X table** ([`src/hardware/broker/mmio/msix_exclusion.rs:40`](../src/hardware/broker/mmio/msix_exclusion.rs#L40 "protected_regions")).
3. **An interrupt masks its line, counts, wakes an armed waiter and ends**, without a lock of its own, IPC or paging ([`src/hardware/broker/irq/dispatch.rs:17-21`](../src/hardware/broker/irq/dispatch.rs#L17-L21 "on_vector"), [`:32`](../src/hardware/broker/irq/dispatch.rs#L32 "on_vector")).

## Decision (proposed)

1. **Kinds.** Device 8, IommuDomain 7 and IrqHandler 6, as the core numbers them ([`src/capabilities/core/types.rs:29-32`](../src/capabilities/core/types.rs#L29-L32 "device 8")). Device rights: bit 0 `ConfigRead`, 1 `ConfigWrite`, 2 `MapBar`, 3 `BindMsi`, 4 `Reset`, 5 `BusMaster`. IommuDomain: 0 `Attach`, 1 `Map`. IrqHandler: 0 `Bind`, 1 `Ack`. Every object is made by the kernel at boot or by a call below; none through `KNEW`.
2. **`KDCR(d, off, width)` and `KDCW(d, off, width, val)`** need `ConfigRead` and `ConfigWrite`, take a width of 1, 2 or 4 bytes at an offset aligned to it, and apply the allow-list of today. Setting bus master needs `BusMaster` as well, and enabling memory space needs `MapBar`.
3. **`KDBR(d, bar) -> H`** needs `MapBar` and, for a memory BAR, returns a device MemoryObject (ADR 0009) with `Map` and `MapWrite` only: it is never sealed, never executable and never mapped over the MSI-X table. The handle lands in the lowest empty slot, as `KTHC` places a thread (ADR 0019). An I/O BAR is refused until the PortRange record lands.
4. **`KDRS(d)`** needs `Reset` and runs function level reset or the reset method of the device; bus master is clear after it.
5. **`KIOA(dom, d)`** needs `Attach` on the domain and `BusMaster` on the device, and applies the isolation-group and ACS checks of today. **`KIOM(dom, iova, m, offset, pages, perms)`** needs `Map` on the domain and `DmaMap` on the MemoryObject; perms 0 unmaps. A sealed object maps for device reads only (ADR 0009, Limits).
6. **`KIRB(src, n, bit) -> H`** needs `BindMsi` for an MSI or MSI-X source on a Device, or `Bind` on an IrqHandler for an INTx line, and `Signal` on the notification `n`. An interrupt then ORs `1 << bit` into `n` from the dispatcher, with the same try-only wake as today. **`KIRA(irq)`** needs `Ack` and unmasks the source.
7. **Revocation** runs the order of the device authority page, synchronously, before the call that triggers it returns: bus master cleared, the device detached from its domain, its sources masked and unbound, its BARs unmapped from every space (ADR 0009, Revocation).

## Why

Every call checks one right on the object it names and then runs the mechanism of the broker of today, so the first unit changes who may ask and not what the kernel does to the device. Placing a returned handle in the lowest empty slot keeps the surface page signatures and matches the thread calls.

## Alternatives

- **One call per object kind for every right.** Rejected: the surface page already counts eight calls, and a right check per call is enough.
- **Interrupts as endpoint messages.** Rejected: an interrupt carries no payload, and a notification bit needs no allocation in the dispatcher, which may take no lock.

## Limits

PortRange objects and the I/O bitmap, devices that no IOMMU translates, hypervisor devices and the wipe between holders are outside this record; each is a decision for the owner and a record of its own. The policy that moves to devmgr is the device authority page, not this record. A new call reaches files beyond the capability lane (ADR 0017, Limits).

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0020-device-calls.md
python3 tools/doc_style/doc_style.py adr/0020-device-calls.md
```
