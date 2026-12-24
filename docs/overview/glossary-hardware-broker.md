# Glossary: Hardware broker

Part of [Glossary](glossary.md).

## Hardware broker

<a id="broker"></a>The ring 0 code through which a driver capsule lists devices, claims one and receives grants on it: MMIO windows, DMA buffers, interrupt bindings and, on x86_64 only, port I/O, each behind its own capability. When a VT-d unit in service covers a claimed PCI device, the broker moves it into the capsule IOMMU domain before powering it, and every grant a process holds is released when it exits. Explained in [The hardware broker](../kernel/hardware-broker.md), with the calls in [Broker ABI](../abi/broker.md). Code: [`src/hardware/broker/mod.rs:31`](../../src/hardware/broker/mod.rs#L31 "claim"), [`src/hardware/broker/claim/claim.rs:26`](../../src/hardware/broker/claim/claim.rs#L26 "claim").

## Held endpoint

A service endpoint that only the services named for it may send to, whatever
capabilities a sender holds. The `HELD` table names the driver endpoints
and who may send to each ([`src/services/registry/held_table.rs:32`](../../src/services/registry/held_table.rs#L32 "HELD")):
the xHCI controller takes sends from the USB class drivers and the Bluetooth
host ([held_lists.rs:55](../../src/services/registry/held_lists.rs#L55 "XHCI_CLIENTS")),
the audio drivers from `audio.server`, and the keyboard, USB HID, I2C-HID, USB
storage and random-source drivers from no capsule at all, because the kernel
drives them itself ([held_lists.rs:28](../../src/services/registry/held_lists.rs#L28 "KERNEL_ONLY")).
Network cards are held to their stacks from a separate list: a wired card takes
sends only from `net.core` and `net.l2`
([held_cards.rs:46](../../src/services/registry/held_cards.rs#L46 "WIRED_STACK")), a Wi-Fi
card from `net.core`, Settings and setup
([held_cards.rs:52](../../src/services/registry/held_cards.rs#L52 "net.core")). Explained in
[IPC](../kernel/ipc.md#who-may-send-to-whom). Code:
[`src/services/registry/held_table.rs:32`](../../src/services/registry/held_table.rs#L32 "HELD").

## Identity domain

A domain mapping physical memory one to one, which no device is given. Every
function found at boot starts blocked until a driver claims it, but for one
firmware reserved memory for (an RMRR on VT-d, an IVMD on AMD-Vi), which keeps
those ranges alone. Explained in
[IOMMU](../kernel/iommu-when-vt-d.md#when-vt-d-comes-into-service). Code:
[`src/arch/x86_64/iommu/unit/bringup/domain.rs:42`](../../src/arch/x86_64/iommu/unit/bringup/domain.rs#L42 "reserved_domain"),
[`src/arch/x86_64/iommu/amd_vi/reserved.rs:35`](../../src/arch/x86_64/iommu/amd_vi/reserved.rs#L35 "give_reserved").

## Inbox

A named, bounded message queue in the kernel into which IPC messages are
delivered, such as `proc.<pid>`, where a capsule requests arrive, and
`stdin.<pid>`, which its parent feeds. An inbox holds 1024 messages by default
and at most 16 MiB. Explained in [IPC](../kernel/ipc.md#limits). Code:
[`src/ipc/nonos_inbox/registry.rs:36`](../../src/ipc/nonos_inbox/registry.rs#L36 "DEFAULT_INBOX_CAPACITY"), [`src/ipc/nonos_inbox/budget/limits.rs:21`](../../src/ipc/nonos_inbox/budget/limits.rs#L21 "INBOX_BYTES_MAX").

## IOMMU

The DMA remapping unit, which limits the memory a device can reach and, with
interrupt remapping, the interrupts it can raise. On Intel VT-d and AMD-Vi
machines every image turns both on at boot and confines each claimed PCI device
to its driver capsule IOMMU domain. A claim on a device no unit in service
can confine and remap is refused, and the boot log says so. Explained in
[IOMMU](../kernel/iommu.md). Code: [`src/hardware/broker/confine/decide.rs:48`](../../src/hardware/broker/confine/decide.rs#L48 "verdict").

## IOMMU domain

A set of I/O page tables the remapping unit applies to the devices attached to
it. The hardware broker gives each driver capsule one domain, shared by every
claimed PCI device that a unit in service covers, which maps only the DMA
buffers granted to the capsule, so the device faults on everything else. ACPI
and platform devices get no domain. Explained in
[IOMMU](../kernel/iommu-per-capsule-domains.md#per-capsule-domains). Code:
[`src/hardware/broker/confine/attach.rs:35`](../../src/hardware/broker/confine/attach.rs#L35 "attach_as").

## Kernel mirror

The kernel module that carries one capsule, named by `CAPSULE_KERNEL_MIRROR` in
its `Capsule.mk`, such as `src/hardware/virtio_rng_capsule` or
`src/userspace/capsule_linux`. It embeds the capsule four files with
`include_bytes!` and spawns it through the spawn gate with the capabilities it
offers. Explained in [Writing a
driver](../drivers/writing-a-driver-service.md#11-the-kernel-mirror). Code:
[`nonos-mk/capsule.mk:165`](../../nonos-mk/capsule.mk#L165 "KERNEL_MIRROR"), [`src/hardware/virtio_rng_capsule/embed.rs:24`](../../src/hardware/virtio_rng_capsule/embed.rs#L24 "DRIVER_VIRTIO_RNG_ELF").
