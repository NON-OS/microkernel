# The hardware broker: the device table and claims

Part of [The hardware broker](hardware-broker.md).

## The device table

At boot `seed_hardware_broker` fills the table from the PCI scan, then adds the legacy platform devices and, on x86_64, the I2C and GPIO controllers the ACPI tables describe ([`src/kernel_core/init/platform/hardware_broker.rs:23-44`](../../src/kernel_core/init/platform/hardware_broker.rs#L23-L44 "seed_hardware_broker")). [PCI and ACPI](pci-and-acpi.md) describes the scan.

Each entry is a `DeviceRecord` of 176 bytes: the device id, the bus kind, the PCI class, subclass and programming interface, the broker class, vendor and device ids, flags, the interrupt line, pin and source, a BAR count and up to six BARs ([`src/hardware/broker/device/record.rs:29-71`](../../src/hardware/broker/device/record.rs#L29-L71 "DeviceRecord")). A PCI device id is its index in the scan, as `init_from_pci` numbers it ([`src/hardware/broker/table/init.rs:33-48`](../../src/hardware/broker/table/init.rs#L33-L48 "init_from_pci")); a platform device is numbered after the last one by `register_platform_device` ([`src/hardware/broker/table/init.rs:48-54`](../../src/hardware/broker/table/init.rs#L48-L54 "register_platform_device")).

| Class | Id | PCI class:subclass matched, or platform source |
|---|---|---|
| `RNG` | `0x0001` | none; no entry gets this class at this commit |
| `BLOCK` | `0x0010` | 01 any, and 08:05 SD host |
| `NETWORK` | `0x0020` | 02 any |
| `DISPLAY` | `0x0030` | 03 any |
| `INPUT` | `0x0040` | 09 any, and the PS/2 keyboard and aux port records |
| `I2C_HID` | `0x0041` | none, from ACPI |
| `AUDIO` | `0x0050` | 04:01 and 04:03 |
| `SERIAL` | `0x0060` | 07:00, and the I2C controllers from ACPI |
| `USB_HOST` | `0x0070` | 0C:03 other than xHCI |
| `USB_HOST_XHCI` | `0x0071` | 0C:03 with programming interface 0x30 |
| `GPIO_CTRL` | `0x0080` | none, from ACPI |
| `OTHER` | `0xFFFF` | everything else |

The ids are in `ids` ([`src/hardware/broker/class.rs:56-79`](../../src/hardware/broker/class.rs#L56-L79 "classify_pci")) and the PCI mapping in `classify_pci` ([`src/hardware/broker/class.rs:56-83`](../../src/hardware/broker/class.rs#L56-L83 "classify_pci")). The PS/2 records come from `register_legacy`, which adds them on every machine and leaves the driver to find out whether an i8042 answers ([`src/hardware/broker/platform.rs:44-53`](../../src/hardware/broker/platform.rs#L44-L53 "register_legacy")).

`MkDeviceList(class, buf, count)` needs `DeviceEnum`. With a count of 0 `sys_device_list` returns how many devices of that class exist; otherwise it copies up to `count` records (`src/syscall/microkernel/device_list.rs`). The base of a window is a physical address, so a record the caller does not hold reads zero in the `base` of every bar that is not kind None; size, kind, aux and flags stay (`table/list.rs` `list_shown`, rule in `broker/shown.rs`). A kind-None bar carries a name, never an address: the `_HID` bytes of a GPIO controller, or the host controller of an I2C-HID record as its device_id (u64::MAX when unresolved, `acpi_i2c/host_id.rs`). Tested in kernel_proofs::device_shown.

## Claims

`MkDeviceClaim(device_id)` needs `Driver`. A device has one holder at a time; `claim` refuses a second with `EBUSY` and returns a fresh [claim epoch](../overview/glossary-claim-epoch.md#claim-epoch) to the first ([`src/hardware/broker/claim/claim.rs:26-48`](../../src/hardware/broker/claim/claim.rs#L26-L48 "claim")). In the same call the broker moves the device into the capsule [IOMMU domain](../overview/glossary-hardware-broker.md#iommu-domain) when a remapping unit in service covers it, powers it to D0 with `power_on_device`, turns off no-snoop requests, and turns Bus Master off if firmware left it on (`master_off.rs`; VMMDev, which reads guest memory past any IOMMU, excepted), so the device masters nothing until its driver turns Bus Master on through `MkPciConfigWrite` once its own rings exist (`src/hardware/broker/claim/claim.rs`). The boot PCI pass turns on only the decoders and leaves Bus Master as firmware left it (`src/bus/pci/assign/command_rule.rs`). When an IOMMU is in service and will not take the device, the claim fails with `ClaimError::Unconfined`, which the caller sees as `EPERM` ([`src/hardware/broker/power.rs:29-33`](../../src/hardware/broker/power.rs#L29-L33 "power_on_device")); [IOMMU](iommu.md) explains when that happens.

Epochs come from one counter that starts at 1, in `next_epoch` ([`src/hardware/broker/claim/state.rs:27-32`](../../src/hardware/broker/claim/state.rs#L27-L32 "CLAIMS")). Every MMIO, DMA, IRQ and PIO request carries the epoch, and one that does not match the live claim is refused as `StaleEpoch`, which the caller sees as `ESTALE`, -116, as `validate` does for DMA ([`src/hardware/broker/dma/map/validate.rs:41-47`](../../src/hardware/broker/dma/map/validate.rs#L41-L47 "validate")). A grant from an earlier claim cannot be reused after a release and a new claim.

A claim also joins the isolation group of the device. What a device reaches without the IOMMU is its group: the other functions of its device unless its function ACS redirects them, the rest of the bus of each upstream port unless the ACS of that port redirects, and every device sharing a conventional PCI bus with it, which no ACS can part. The broker turns the needed ACS bits on where a port offers them, and reads them back; a bit the capability does not offer counts as hard-wired, as Linux takes it, while a function with no ACS capability redirects nothing (`src/hardware/broker/confine/acs_rule.rs`, `fn redirects`). Sunrise Point, Union Point and 7th/8th-gen mobile PCH root ports keep ACS in dwords with control at +8, and Intel root complex integrated endpoints on bus 0 count as redirecting (VT-d 3.16), both by the Linux quirks (`src/hardware/broker/confine/acs_layout.rs`, `fn layout`; K11b). Peers across the root bus count only as the functions of a root port itself, as Linux takes them. One capsule holds a group at a time: a claim whose group reaches a device in the domain of another capsule is refused (`src/hardware/broker/confine/acs_path.rs`, `fn path`; `src/hardware/broker/confine/acs_reach.rs`, `fn group_by_hop`; `src/hardware/broker/confine/join.rs`, `fn join`). A refused claim says which member blocks it, the hop it reaches the device past and the process that holds it, and returns `EBUSY` (`src/hardware/broker/confine/join_group.rs`, `fn group_held`). A device behind a bridge to conventional PCI reaches the IOMMU under the id of the bridge as well: the secondary bus of a PCIe-to-PCI bridge with device and function 0, the id of a legacy PCI bridge itself. Each such alias joins the domain of the claimer with the device and leaves with it, and an alias another capsule holds refuses the claim (`src/hardware/broker/confine/acs_alias.rs`, `fn aliases`; `src/hardware/broker/confine/join_alias.rs`, `fn join_aliases`). Tested in kernel_proofs::acs_group.
