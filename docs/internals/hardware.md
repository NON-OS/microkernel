# hardware, bus and drivers

These three modules are the kernel device layer, and the division between them is the point. `src/hardware/` is the **broker**: the security mediator through which a userland driver capsule claims a device and receives confined MMIO/DMA/IRQ/PIO grants: no driver touches hardware without going through it. `src/bus/` is the low-level PCI bus underneath (raw config access, enumeration, BAR assignment). `src/drivers/` holds only the handful of drivers the kernel keeps for its own boot; every other driver is a userland capsule.

## bus

`src/bus/mod.rs` is thin (`pub mod pci; pub use pci::*;`) so `bus` today *is* the PCI subsystem: raw config-space I/O, enumeration, BAR/command enabling, resource-window assignment, and (x86) AER error reporting. It is the hardware-access primitive the broker and the boot path build on.

| Item | Where | What it does |
|---|---|---|
| `init` | `src/bus/pci/init.rs:25` | Enumerate the PCI bus. |
| `pci_read32` / `pci_write32` | [`src/bus/pci/config.rs:23`](../../src/bus/pci/config.rs#L23 "pci_read32") / `:37` | Raw config-space access (8/16/32-bit). |
| `find_device_by_id` / `enumerate_devices` | [`src/bus/pci/find.rs:67`](../../src/bus/pci/find.rs#L67 "enumerate_devices") / `:84` | Find a device, or list them all. |
| `struct PciDevice` | [`src/bus/pci/find.rs:67`](../../src/bus/pci/find.rs#L67 "enumerate_devices") | A discovered PCI device. |

## drivers

`src/drivers/mod.rs` declares only `pci`, and re-exports `init_pci`. It is the **only** driver module in the kernel: PCI enumeration, which the microkernel boot path needs. The kernel drives no RNG device; its entropy comes from the CPU and the entropy capsule. Every other driver is a userland capsule under `src/hardware/*_capsule/`. The bounds a driver capsule is held to are the grants of the broker (`src/hardware/broker/`).

| Item | Where | What it does |
|---|---|---|
| `init_pci` | [`src/drivers/pci/manager/global.rs:34`](../../src/drivers/pci/manager/global.rs#L34 "init_pci") | Initialize the kernel PCI manager. |

## Parts

- [The broker is the gate; hardware](hardware-broker-gate.md)
- [Wiring; See also](hardware-wiring.md)
