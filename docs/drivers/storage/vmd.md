# Intel VMD

How NONOS reaches an NVMe drive that firmware hides behind an Intel Volume Management Device, what has not been tested, and what to change in firmware setup when the drive does not show.

## What VMD does to a disk

With RST or VMD on in firmware, the NVMe drives, and on some boards the SATA controller, leave PCI segment 0. They sit in a private PCI domain behind one Intel function: config space through its BAR0 (CFGBAR), memory through BAR2 and BAR4 ([`src/drivers/pci/vmd/domain/mod.rs:29-42`](../../../src/drivers/pci/vmd/domain/mod.rs#L29-L42 "ConfigPort"), `ConfigPort`). No disk driver can see a drive there until something brings that domain up, and the installer then shows no disk.

## What NONOS does

The PCI layer of the kernel brings the domain of each VMD up itself, with the Linux vmd driver as the reference its comments name, and lists the drives behind it after its scan of segment 0 ([`src/drivers/pci/manager/enumerate.rs:55-66`](../../../src/drivers/pci/manager/enumerate.rs#L55-L66 "enumerate_all_buses"), `children`). For each VMD it finds ([`src/drivers/pci/vmd/bring_up.rs:33-73`](../../../src/drivers/pci/vmd/bring_up.rs#L33-L73 "bring_up"), `bring_up`):

1. It turns on memory decoding and bus mastering on the VMD.
2. It maps CFGBAR, which must be at least 1 MiB: one MiB of config space per child bus.
3. It reads where the child buses start from VMCAP (0x40) and VMCONFIG (0x44): bus 0, 128 or 224 ([`src/drivers/pci/vmd/domain/bus.rs:30-47`](../../../src/drivers/pci/vmd/domain/bus.rs#L30-L47 "bus_start"), `bus_start`).
4. It picks the window for child memory from one MEMBAR: MEMBAR1 below 4 GiB first, then MEMBAR2 past the 8 KiB of MSI-X pages of the VMD itself, then MEMBAR1 above 4 GiB ([`src/drivers/pci/vmd/domain/window.rs:41-57`](../../../src/drivers/pci/vmd/domain/window.rs#L41-L57 "pick_window"), `pick_window`).
5. It numbers the child buses and places every child BAR itself, instead of trusting what the firmware left.
6. It gives the domain a PCI segment from 0x1000 up, and routes the config space of the domain through CFGBAR ([`src/drivers/pci/vmd/registry.rs:28-30`](../../../src/drivers/pci/vmd/registry.rs#L28-L30 "SEGMENT_BASE"), `SEGMENT_BASE`).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    Scan[scan segment 0] --> Found{Intel VMD id}
    Found -->|no| Root[disks on the root bus]
    Found -->|yes| Cfg[map CFGBAR]
    Cfg --> Bus[child bus start from VMCONFIG]
    Bus --> Win[pick a MEMBAR window]
    Win --> Assign[numbers buses, places BARs]
    Assign --> List[lists functions to the broker]
    List --> Nvme[driver.nvme0 finds the drive]
```

The functions behind a VMD reach the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker) like any others, and the NVMe [capsule](../../overview/glossary-boot-root-record.md#capsule) `driver.nvme0` finds the drive by its class, as on a machine without VMD; see [NVMe](nvme.md). Each of them but a display has Bus Master cleared as it is listed, so it reaches no memory until the driver that claims it turns the bit on ([`src/drivers/pci/vmd/enumerate.rs:67-70`](../../../src/drivers/pci/vmd/enumerate.rs#L67-L70 "stop_master"), `stop_master`).

A drive behind a VMD never interrupts: its MSI lands on the vectors of the VMD itself, which nothing services, so it is listed with no interrupt and the NVMe driver polls, as it does on every machine ([`src/drivers/pci/vmd/probe.rs:56-58`](../../../src/drivers/pci/vmd/probe.rs#L56-L58 "interrupt_line"), `interrupt_line`). Its DMA reaches the [IOMMU](../../overview/glossary-hardware-broker.md#iommu) under the requester id of the VMD, and the broker uses that id when it confines the drive to the [IOMMU domain](../../overview/glossary-hardware-broker.md#iommu-domain) of its capsule ([`src/drivers/pci/vmd/registry.rs:55-60`](../../../src/drivers/pci/vmd/registry.rs#L55-L60 "dma_requester"), `dma_requester`; [`src/drivers/pci/vmd/registry.rs:55-60`](../../../src/drivers/pci/vmd/registry.rs#L55-L60 "dma_requester"), `pci_address`).

The VMD function itself gets no driver. The inventory of the kernel files a VMD of class 01h as `StorageVmd`, which nothing starts ([`src/hardware/inventory/classify_storage.rs:30-40`](../../../src/hardware/inventory/classify_storage.rs#L30-L40 "SUBCLASS_RAID"), `StorageVmd`), and the SATA capsule refuses it by id ([`userland/capsule_driver_ahci/src/discover/rule.rs:38-46`](../../../userland/capsule_driver_ahci/src/discover/rule.rs#L38-L46 "INTEL_VMD_DEVICE_IDS"), `INTEL_VMD_DEVICE_IDS`).

## Which VMDs

Thirteen Intel device ids, taken from the table of the Linux vmd driver: 8086:201d, 28c0, 467f, 4c3d, 7d0b, 9a0b, a77f, ad0b, b06f, b60b, b07f, d70b and d73b ([`src/drivers/pci/vmd/domain/ids.rs:26-35`](../../../src/drivers/pci/vmd/domain/ids.rs#L26-L35 "VMD_DEVICE_IDS"), `VMD_DEVICE_IDS`). 8086:28c1 is left out: the comment there says its bus range comes from BIOS data in MEMBAR2, which NONOS does not read, so a drive behind it stays hidden. For twelve of the ids the child buses may start above bus 0, as VMCAP and VMCONFIG say; 201d always starts at bus 0 ([`src/drivers/pci/vmd/domain/ids.rs:34-39`](../../../src/drivers/pci/vmd/domain/ids.rs#L34-L39 "BUS_RESTRICTED"), `BUS_RESTRICTED`).

## What has not been tested

The bring-up has not run on a machine with a VMD in this release, and no QEMU target in `mk/` attaches one. What is tested is the part that needs no hardware. `userland/kernel_proofs` drives the id table, the bus start, the CFGBAR offsets, the window choice and the whole assignment walk against a simulated bus (`userland/kernel_proofs/src/vmd_domain/mod.rs:17-33`, `sim`). All 3535 tests of the crate passed on 2026-12-21.

## Reading the log

The kernel writes these lines itself, so they appear in every image:

- `[VMD] no Intel VMD on segment 0; disks are on the root bus` ([`src/drivers/pci/vmd/ensure.rs:34-38`](../../../src/drivers/pci/vmd/ensure.rs#L34-L38 "found"), `found`).
- `[VMD] <id> at bus <n> dev <n>: RST/VMD is on; bringing up the drives behind it`, then the segment, buses and functions it assigned, and one line for each function found with its class. An NVMe drive shows class 010802 ([`src/drivers/pci/vmd/report.rs:25-71`](../../../src/drivers/pci/vmd/report.rs#L25-L71 "announce"), `announce`, `child`).
- A step that fails says `[VMD] <why>; drives behind it stay hidden` ([`src/drivers/pci/vmd/report.rs:39-43`](../../../src/drivers/pci/vmd/report.rs#L39-L43 "hidden"), `hidden`).

After that, the `[BLOCK]` lines name the NVMe disk when it carries NONOS; see [Storage drivers](README-disks.md#how-a-disk-becomes-the-nonos-disk).

## When the drive does not show

If the bring-up stops, or the drive behind the VMD does not come up, set the firmware storage mode to AHCI or turn VMD off. The installer says so when it finds no disk and an Intel RST or VMD controller is on the bus, and it warns that a Windows already installed may need switching to AHCI first; see [AHCI and Intel RST](ahci-and-rst.md#what-to-change-in-firmware-setup).

The installer recognises every VMD id the kernel brings up, and 8086:28c1, which it does not, whatever class the function reports (`userland/nonos_blk_client/src/driver/pci.rs`, `INTEL_VMD`). `blk_client_proofs` holds the list to the one in the kernel ([`userland/blk_client_proofs/src/tests/vmd_ids_tests.rs`](../../../userland/blk_client_proofs/src/tests/vmd_ids_tests.rs)), so a VMD added to the kernel and not to the installer fails the proofs.

## See also

- [Storage drivers](README.md)
- [NVMe](nvme.md)
- [AHCI and Intel RST](ahci-and-rst.md)
- [PCI and ACPI](../../kernel/pci-and-acpi.md)
- [IOMMU](../../kernel/iommu.md)
- [Hardware broker](../../kernel/hardware-broker.md)
