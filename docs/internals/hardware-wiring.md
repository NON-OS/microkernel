# Hardware wiring

Part of [hardware, bus and drivers](hardware.md). This page lists who calls the device layer and what it calls in turn, each edge read from a call site in `src/`. The broker is reached from three places only: boot seeds its table, the syscall layer brings capsule requests to it, and process exit gives devices back.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    boot["kernel_core init"]:::ring0
    sys["syscall microkernel"]:::ring0
    exit["process exit"]:::ring0
    broker["hardware::broker"]:::ring0
    bus["bus::pci"]:::ring0
    drv["drivers::pci"]:::ring0
    mem["memory::iommu"]:::ring0
    arch["arch IOMMU, watchdog"]:::ring0
    boot -->|assign, scan, seed| bus
    boot -->|init_from_pci| broker
    sys -->|claim, map, bind, grant| broker
    exit -->|claims_exit_begin, drains| broker
    broker -->|domains, translates| mem
    broker -->|config transport, MSI info| drv
    bus -->|read32_unchecked| drv
    arch -->|enumerate_devices| bus
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Callers

- **Boot.** `init_platform_baseline` calls `bus::pci::assign_unassigned` and `bus::pci::init`, then `seed_hardware_broker`, which builds the broker table from the `drivers::pci` manager list ([`src/kernel_core/init/platform/baseline.rs:50-60`](../../src/kernel_core/init/platform/baseline.rs#L50-L60 "seed_hardware_broker"), [`src/kernel_core/init/platform/hardware_broker.rs:31`](../../src/kernel_core/init/platform/hardware_broker.rs#L31 "init_from_pci")). On x86_64 the same step reports AER and closes ACS switches before any claim ([`src/kernel_core/init/platform/hardware_broker.rs:34-39`](../../src/kernel_core/init/platform/hardware_broker.rs#L34-L39 "close_switches")).
- **Syscalls.** The handlers under `src/syscall/microkernel/` for device, mmio, dma, irq, pio, pci, acpi, battery and hv_vmbus call the broker; the device claim is [`sys_device_claim`](../../src/syscall/microkernel/device.rs#L30 "sys_device_claim") and the release [`sys_device_release`](../../src/syscall/microkernel/device.rs#L52 "sys_device_release").
- **Exit.** `release_if_last` in `process::exit` runs the claim exit and the four grant drains when the last thread of a group ends ([`src/process/exit/devices.rs:45-50`](../../src/process/exit/devices.rs#L45-L50 "claims_exit_begin")); `finalize` fences MMIO after the exit ([`src/process/exit/finalize.rs:40`](../../src/process/exit/finalize.rs#L40 "after_exit")).
- **arch.** The x86_64 IOMMU bring-up reads the `bus` table ([`src/arch/x86_64/iommu/unit/bringup/assign.rs:36`](../../src/arch/x86_64/iommu/unit/bringup/assign.rs#L36 "enumerate_devices")).

## Callees

- **memory.** Confinement asks `memory::iommu` whether a unit translates a device and what posture holds ([`src/hardware/broker/confine/attach.rs:25-26`](../../src/hardware/broker/confine/attach.rs#L25-L26 "no_iommu")).
- **drivers.** The broker table and the MSI index take `drivers::pci` types ([`src/hardware/broker/table/init.rs:25`](../../src/hardware/broker/table/init.rs#L25 "PciDevice")); `bus` reads config through the `drivers::pci` accessor ([`src/bus/pci/config.rs:24`](../../src/bus/pci/config.rs#L24 "read32_unchecked")).
- **capabilities and process.** Port-only confinement reads the `Dma` and `Mmio` bits of the claimant ([`src/hardware/broker/confine/one.rs:60-63`](../../src/hardware/broker/confine/one.rs#L60-L63 "port_only_held")); `holder_of` reads the thread group from the process table ([`src/hardware/broker/holder/mod.rs:28-30`](../../src/hardware/broker/holder/mod.rs#L28-L30 "holder_of")).
- **security.** The `*_capsule` spawners verify the NONOS ID certificate of the driver they start ([`src/hardware/piix_ide_capsule/spawn.rs:29`](../../src/hardware/piix_ide_capsule/spawn.rs#L29 "IdCertVerifyError")).

## Limits

- Nothing in `src/` fills the global `PCI_MANAGER`, so `scan_and_collect` walks every bus with `enumerate_all_buses` each time it is called, and that walk is what seeds the broker ([`src/drivers/pci/manager/global.rs:31-47`](../../src/drivers/pci/manager/global.rs#L31-L47 "enumerate_all_buses"), [`src/kernel_core/init/platform/hardware_broker.rs:24`](../../src/kernel_core/init/platform/hardware_broker.rs#L24 "scan_and_collect_safe")).
- The edges here are call sites in the tree; a run on hardware is a separate matter, tracked by the open O-D rows ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
grep -rn "crate::hardware::broker" src/syscall/microkernel | cut -d: -f1 | sort -u
grep -rn "crate::bus::" src --include=*.rs | grep -v "^src/bus"
```

## See also

- [Hardware broker](../kernel/hardware-broker.md) and [Broker API](../drivers/broker-api.md): the behaviour, kernel and driver sides.
- [Drivers](../drivers/README.md) and [Writing a driver](../drivers/writing-a-driver.md): the capsule driver model.
- [IOMMU](../kernel/iommu.md) and [PCI and ACPI](../kernel/pci-and-acpi.md).
