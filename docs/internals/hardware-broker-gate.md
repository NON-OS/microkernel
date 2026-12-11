# hardware, bus and drivers: The broker is the gate; hardware

Part of [hardware, bus and drivers](hardware.md).

## The broker is the gate

```mermaid
flowchart TB
    capsule["driver capsule (ring 3)"] -->|syscall| sys["syscall::microkernel (dma/pci/device/pio)"]
    sys --> claim["broker::claim<br/>hardware/broker/claim/claim.rs:27"]
    claim --> attach["confine::attach<br/>hardware/broker/confine/attach.rs:34"]
    attach --> dom["IommuDomain per capsule<br/>(memory::iommu)"]
    claim --> grants{"grants"}
    grants --> mmio["map_for_caller (MMIO)<br/>broker/mmio/map.rs:49"]
    grants --> dma["map_for_caller (DMA)<br/>broker/dma/map/transaction.rs:26"]
    grants --> irq["bind (IRQ)<br/>broker/irq/bind/bind.rs:23"]
    grants --> pio["grant_for_caller (PIO, x86)<br/>broker/pio/access/grant_for_caller.rs:23"]
    exit["process teardown"] -->|release_all_for_pid| rel["broker::release<br/>broker/claim/release.rs:24"]
    table["device table"] --- scan["bus::pci scan<br/>bus/pci/init.rs:25"]
```

A capsule claims a device by pid; the broker gives that capsule its own IOMMU domain and moves the device into it, out of the blocked state every function found at boot starts in. Each grant kind (MMIO window, DMA buffer, IRQ binding, port I/O) is a separate brokered call, each needing its own capability bit. When the process ends, teardown calls `release_all_for_pid` and the broker retires the device: bus mastering off, its BAR mappings revoked, the function reset, its DMA frames freed, then the domain detached (`retire` in [`src/hardware/broker/claim/leave.rs:31`](../../src/hardware/broker/claim/leave.rs#L31 "retire")). The device table the broker works from is built from the `bus::pci` bus scan.

## hardware

```
src/hardware/
  broker/           the device-claim + grant engine
    claim/          claim, release, quiesce
    confine/        attach (per-capsule IOMMU domain), the confinement table, posture
    mmio/ dma/ irq/ pio/   the four grant kinds (pio is x86-only)
    pci/            the brokered PCI config-access gate
    class.rs, table/, windows.rs, power.rs
  inventory/        device scan + family classification
  block_device/     a block abstraction over ahci/nvme/virtio/usb-msc
  <device>_capsule/ one packager per driver (spawn + embed + state), e.g. nvme_capsule, xhci_capsule
```

| Item | Where | What it does |
|---|---|---|
| `claim` | [`src/hardware/broker/claim/claim.rs:26`](../../src/hardware/broker/claim/claim.rs#L26 "claim") | A capsule claims a device by pid. |
| `release` / `release_all_for_pid` | [`src/hardware/broker/claim/release.rs:50`](../../src/hardware/broker/claim/release.rs#L50 "release") / `:51` | Drop one claim, or all a pid holds. |
| `attach` | [`src/hardware/broker/confine/attach.rs:30`](../../src/hardware/broker/confine/attach.rs#L30 "attach") | Give the capsule an `IommuDomain` and move the device into it (`:88-99`). |
| `map_for_caller` (MMIO) | [`src/hardware/broker/mmio/map.rs:44`](../../src/hardware/broker/mmio/map.rs#L44 "map_for_caller") | Grant an MMIO window. |
| `map_for_caller` (DMA) | [`src/hardware/broker/dma/map/transaction.rs:27`](../../src/hardware/broker/dma/map/transaction.rs#L27 "map_for_caller") | Grant a DMA buffer. |
| `bind` (IRQ) | `src/hardware/broker/irq/bind/bind.rs:23` | Bind an interrupt (arch variants for GICv3/PLIC). |
| `grant_for_caller` (PIO) | [`src/hardware/broker/pio/access/grant_for_caller.rs:23`](../../src/hardware/broker/pio/access/grant_for_caller.rs#L23 "grant_for_caller") | Grant x86 port I/O. |
| `read` (brokered PCI) | [`src/hardware/broker/pci/read.rs:27`](../../src/hardware/broker/pci/read.rs#L27 "read") | A brokered PCI config read. |
| `classify_pci` | [`src/hardware/broker/class.rs:56`](../../src/hardware/broker/class.rs#L56 "classify_pci") | Classify a PCI device by class/subclass/prog-if. |
| `init_from_pci` | [`src/hardware/broker/table/init.rs:33`](../../src/hardware/broker/table/init.rs#L33 "init_from_pci") | Build the device table from the bus scan. |
| `scan` | [`src/hardware/inventory/scan.rs:27`](../../src/hardware/inventory/scan.rs#L27 "scan") | Scan and record present devices. |
