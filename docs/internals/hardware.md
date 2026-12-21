# Hardware, bus and drivers

Three modules make up the kernel device layer. `src/bus/` scans the PCI bus once and keeps a table of what it found, `src/drivers/` keeps only the PCI manager and the config-space accessor under both, and `src/hardware/` holds the broker, the one path by which a driver capsule claims a device and receives MMIO, DMA, IRQ and port grants. The guarantee: no capsule reaches a device except through a broker claim, and a claim confines the device to the IOMMU domain of the capsule before it powers it ([`src/hardware/broker/claim/claim.rs:34`](../../src/hardware/broker/claim/claim.rs#L34 "port_only")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    assign["bus::pci::assign_unassigned<br/>empty BARs placed"]:::ring0
    scan["bus::pci::init<br/>one scan, 256 rows"]:::ring0
    acc["drivers::pci accessor<br/>ECAM or 0xCF8"]:::ring0
    mgr["drivers::pci manager<br/>scan_and_collect_safe"]:::ring0
    broker["hardware::broker table<br/>init_from_pci"]:::ring0
    capsule["driver capsule"]:::ring3
    assign -->|then| scan
    scan -->|reads config through| acc
    mgr -->|reads config through| acc
    scan -->|then seed_hardware_broker| mgr
    mgr -->|PciDevice list| broker
    capsule -->|MkDeviceClaim, grant calls| broker
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## bus

`src/bus/mod.rs` is `pub mod pci; pub use pci::*;`, so `bus` is the PCI subsystem: config access, the scan, BAR and window assignment, and on x86_64 AER reporting ([`src/bus/pci/mod.rs:20-21`](../../src/bus/pci/mod.rs#L20-L21 "aer")). It does not touch ports itself. Its dword read and write go through the accessor in `drivers::pci`, which picks ECAM or the 0xCF8 port pair from what the platform published ([`src/bus/pci/config.rs:23-25`](../../src/bus/pci/config.rs#L23-L25 "read32_unchecked")). An absent function reads as all ones ([`src/drivers/pci/config/unchecked.rs:32`](../../src/drivers/pci/config/unchecked.rs#L32 "read32_unchecked")).

At boot, `init_platform_baseline` places the BARs the firmware left empty, then scans, then seeds the broker, so every table records the addresses devices decode at ([`src/kernel_core/init/platform/baseline.rs:50-60`](../../src/kernel_core/init/platform/baseline.rs#L50-L60 "assign_unassigned")). The broker table is built from the `drivers::pci` manager list, not from the `bus` table ([`src/kernel_core/init/platform/hardware_broker.rs:24-31`](../../src/kernel_core/init/platform/hardware_broker.rs#L24-L31 "scan_and_collect_safe")); a failed scan leaves it empty.

The scan runs once. `init` wraps it in a `Once`, so a later or racing caller waits for the first scan and returns ([`src/bus/pci/init.rs:26-31`](../../src/bus/pci/init.rs#L26-L31 "SCAN")). The table holds at most `MAX_DEVICES`, 256 rows, filled in ascending bus order ([`src/bus/pci/types.rs:27`](../../src/bus/pci/types.rs#L27 "MAX_DEVICES")). A function past the cap is left out and its bus recorded; `listed_through` tells a caller whether every bridge that could hold a bus made it into the table ([`src/bus/pci/listed.rs:32`](../../src/bus/pci/listed.rs#L32 "listed_through")).

| Item | Where | What it does |
|---|---|---|
| `init` | [`src/bus/pci/init.rs:26`](../../src/bus/pci/init.rs#L26 "init") | Scan every function once and log the valid ones to serial. |
| `pci_read32` / `pci_write32` | [`src/bus/pci/config.rs:23`](../../src/bus/pci/config.rs#L23 "pci_read32") / [`:37`](../../src/bus/pci/config.rs#L37 "pci_write32") | Dword config access; the 8 and 16 bit reads take the dword and shift. |
| `find_devices` | [`src/bus/pci/find.rs:24`](../../src/bus/pci/find.rs#L24 "find_devices") | Every scanned device of a class and subclass. |
| `enumerate_devices` | [`src/bus/pci/find.rs:38`](../../src/bus/pci/find.rs#L38 "enumerate_devices") | Every scanned device as a `PciDeviceExt`. |
| `struct PciDevice` | [`src/bus/pci/types.rs:58`](../../src/bus/pci/types.rs#L58 "PciDevice") | One scanned function: address, ids, class, BARs. |
| `assign_unassigned` / `set_windows` | [`src/bus/pci/mod.rs:32`](../../src/bus/pci/mod.rs#L32 "assign_unassigned") | Give BARs the firmware left empty an address inside the bridge windows. |

## drivers

`src/drivers/mod.rs` declares one module, `pci`, and re-exports the manager. Its header says the legacy device stacks are off in every microkernel profile and that the kernel drives no RNG device ([`src/drivers/mod.rs:21-22`](../../src/drivers/mod.rs#L21-L22 "RNG")). Every other driver is a userland capsule; its kernel-side half is a `*_capsule` packager under `src/hardware/` ([`src/hardware/mod.rs`](../../src/hardware/mod.rs)).

| Item | Where | What it does |
|---|---|---|
| `scan_and_collect_safe` | [`src/drivers/pci/manager/global.rs:49`](../../src/drivers/pci/manager/global.rs#L49 "scan_and_collect_safe") | The device list the broker table is built from. |
| `scan_and_collect` | [`src/drivers/pci/manager/global.rs:41-47`](../../src/drivers/pci/manager/global.rs#L41-L47 "enumerate_all_buses") | The devices of the global `PCI_MANAGER`, which nothing in `src/` fills, so in practice a walk of every bus. |
| `read32_unchecked` / `write32_unchecked` | [`src/drivers/pci/config/unchecked.rs:32`](../../src/drivers/pci/config/unchecked.rs#L32 "read32_unchecked") | The scan accessor: the offset rounded to its dword, an unreachable write dropped. |

## Three PCI paths

They are distinct, and only one is open to a capsule. `bus::pci` is the raw scan, `drivers::pci` the manager and the config transport under both, and `hardware::broker::pci` the brokered config read and write a capsule reaches through the syscall layer ([`src/hardware/broker/exports.rs:68`](../../src/hardware/broker/exports.rs#L68 "pci_config_read")).

## Limits

- The table stops at 256 functions; on a machine with more the rest are left out, and `listed_through` is the only signal ([`src/bus/pci/listed.rs:29-34`](../../src/bus/pci/listed.rs#L29-L34 "FIRST_LEFT_OUT")).
- AER reporting is built on x86_64 only ([`src/bus/pci/mod.rs:20`](../../src/bus/pci/mod.rs#L20 "x86_64")).
- O-D15, every DMA-capable driver mapping only through the IOMMU with an outside DMA refused and recorded, is open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml bus::
cargo test --manifest-path userland/kernel_proofs/Cargo.toml pci_
python3 tools/doc_cite/doc_cite.py docs/internals/hardware.md
```

The whole `kernel_proofs` suite passed 3,324 tests on 2026-12-14 (3,322 in the library, 2 in `tests/cpu_floor.rs`).

## Parts

- [The broker gate](hardware-broker-gate.md): claim, confinement, the four grant kinds, release and exit.
- [Wiring](hardware-wiring.md): what calls the device layer and what it calls.
