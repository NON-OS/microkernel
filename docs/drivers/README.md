# Drivers

Which page covers each kind of device, how NONOS finds a device and starts and confines its driver, and every driver capsule in the tree.

## Pages in this section

To check one machine devices, look them up in the [support matrix](../hardware/MATRIX.md) first. These pages explain the drivers behind each row.

| Page | What it covers |
|---|---|
| [Broker API](broker-api.md) | every call a driver makes to the kernel, and what the kernel checks |
| [Writing a driver](writing-a-driver.md) | the virtio-rng driver built step by step, from manifest to proof crate |
| [Starting a driver](starting-a-driver.md) | the spawn order, the gates that refuse a driver, and who may send to its endpoint |
| [Driver capsules and images](driver-capsules.md) | which driver capsules each image carries, and every driver capsule in the tree |
| [Platform](platform.md) | processor cores, VT-d and AMD-Vi, the TPM, the power button and volume keys, GPIO |
| [Display](display.md) | the firmware framebuffer, virtio-gpu, and the GPUs NONOS cannot drive |
| [Audio: Intel HD Audio](audio.md) | the HD Audio driver, the audio server, and the machines that cannot play |
| [Input drivers](input/README.md) | how a key press or a touch reaches an app, and keyboard layouts |
| [PS/2 keyboard and mouse](input/ps2.md) | the i8042 keyboard, mouse and aux-port touchpad |
| [I2C-HID touchpads](input/i2c-hid.md) | touchpads on Intel LPSS and AMD I2C controllers, and their gestures |
| [USB and the xHCI host controller](usb/README.md) | the xHCI driver and the USB class drivers above it |
| [USB keyboards and mice](usb/hid.md) | `driver.usb_hid0` and the devices it binds |
| [USB hubs](usb/hubs.md) | why a device behind a hub is not reached yet |
| [Storage drivers](storage/README.md) | every disk driver, and how one disk becomes the NONOS disk |
| [NVMe](storage/nvme.md) | `driver.nvme0` and its limits |
| [AHCI SATA and Intel RST](storage/ahci-and-rst.md) | `driver.ahci0`, and Intel controllers in RAID mode |
| [Intel VMD](storage/vmd.md) | NVMe drives the firmware hides behind a VMD |
| [SD cards and eMMC](storage/sd-and-emmc.md) | soldered eMMC, and the SD card readers NONOS does not drive |
| [USB mass storage](storage/usb-mass-storage.md) | USB sticks and disks through `driver.usb_msc0` |
| [Wi-Fi drivers](wifi/README.md) | the two Wi-Fi drivers, and a scan and a join from Settings to the radio |
| [Realtek RTL8821CE](wifi/rtl8821ce.md) | the Wi-Fi driver with a real-hardware report |
| [Intel Wi-Fi (iwlwifi)](wifi/iwlwifi.md) | which Intel cards boot, which are refused, and why |
| [Wi-Fi chips with no driver](wifi/not-supported.md) | how to tell whether your chip has a driver, and what to use instead |
| [Ethernet drivers](ethernet/README.md) | every wired driver, and the receive fault of 0.9.2 |
| [Intel Ethernet](ethernet/intel.md) | e1000, e1000e, igb, igc and ixgbe, all in `microkernel-full-gui` |
| [Realtek Ethernet](ethernet/realtek.md) | the RTL8139 and RTL8169 family drivers |
| [USB networking](ethernet/usb-net.md) | the five USB network drivers: CDC ECM, CDC NCM and RNDIS in `microkernel-full-gui`, AX88179 and RTL8153 in their own profiles |

## The model

A device driver in NONOS is a [driver capsule](../overview/glossary-dma-pool.md#driver-capsule): a signed, unprivileged program under `userland/capsule_driver_<name>`, started by the kernel like any other [capsule](../overview/glossary-boot-root-record.md#capsule). The few platform pieces that stay in the kernel are listed under [Drivers inside the kernel](#drivers-inside-the-kernel). A driver capsule never maps physical memory and never runs `in` or `out` itself. It asks the [hardware broker](../overview/glossary-hardware-broker.md#hardware-broker) in `src/hardware/broker` for each window it needs, and the broker records every [grant](../overview/glossary-dma-pool.md#grant) so it can take it back.

A driver life has five steps. It lists the devices the broker knows, claims one, takes MMIO, DMA, IRQ and PIO grants for its registers, buffers, interrupts and ports, serves the device to its clients over IPC on a named service [endpoint](../overview/glossary-dma-pool.md#endpoint), and releases everything when it stops or exits.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    seed[seed_hardware_broker]:::ring0 -->|PCI and ACPI records| table[broker table]:::ring0
    table -->|family found| present[present]:::ring0
    present -->|spawn plan| spawn[spawn_verified]:::ring0
    spawn -->|signed ELF| cap[driver capsule]:::ring3
    cap -->|MkDeviceList| table
    cap -->|MkDeviceClaim| claim[claim]:::ring0
    claim -->|MMIO, DMA, IRQ and PIO grants| cap
    cap -->|serves IPC| ep[service endpoint]:::ring0
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

The kernel fills the broker table at boot, the spawn plan asks `present` whether the machine has the device, `spawn_verified` starts the capsule, and the capsule makes the calls in [Broker API](broker-api.md), from `MkDeviceList` and `MkDeviceClaim` onward. [Writing a driver](writing-a-driver.md) walks through one real driver end to end. [Starting a driver](starting-a-driver.md) gives the spawn order and the gates that refuse a driver, and [Driver capsules and images](driver-capsules.md) which image carries which driver.

## How a device is found

`seed_hardware_broker` scans PCI, hands the functions to `init_from_pci`, adds the PS/2 records with `register_legacy_platform_devices`, and on x86_64 registers the I2C controllers, I2C-HID touchpads and GPIO controllers that only ACPI describes ([`src/kernel_core/init/platform/hardware_broker.rs:31-50`](../../src/kernel_core/init/platform/hardware_broker.rs#L31-L50 "init_from_pci")). The `device_id` of a PCI function is its index in the scan ([`src/hardware/broker/table/init.rs:33-48`](../../src/hardware/broker/table/init.rs#L33-L48 "init_from_pci")). `register_platform_device` gives a platform record the next id above the largest one, or `0x1_0000_0000` when the table is empty ([`src/hardware/broker/table/init.rs:50-56`](../../src/hardware/broker/table/init.rs#L50-L56 "device_id")).

The i8042 keyboard controller cannot be enumerated, so `register_legacy` always writes a keyboard record on ports 0x60 to 0x64 with IRQ 1 and a mouse record on IRQ 12 ([`src/hardware/broker/platform.rs:44-78`](../../src/hardware/broker/platform.rs#L44-L78 "register_legacy")). The PS/2 driver claims the record, asks with `controller_answers` whether an i8042 is behind it, and leaves when none is ([`userland/capsule_driver_ps2_input/src/setup/probe.rs:31-42`](../../userland/capsule_driver_ps2_input/src/setup/probe.rs#L31-L42 "controller_answers")).

A record that comes from ACPI or from `register_legacy` has no PCI address. The broker does not move such a device into an [IOMMU domain](../overview/glossary-hardware-broker.md#iommu-domain), and `attach` lets its claim through as it is ([`src/hardware/broker/confine/attach.rs:30-33`](../../src/hardware/broker/confine/attach.rs#L30-L33 "attach")).

Each entry is a 176-byte `DeviceRecord` ([`src/hardware/broker/device/record.rs:29-69`](../../src/hardware/broker/device/record.rs#L29-L69 "DeviceRecord")). [Broker API](broker-api-capabilities.md#the-device-record) lists its fields.

## The hardware inventory

`src/hardware/inventory` sorts every broker record into a `HardwareFamily` ([`src/hardware/inventory/family.rs:6-42`](../../src/hardware/inventory/family.rs#L6-L42 "HardwareFamily")) through `classify_device` ([`src/hardware/inventory/family.rs:6-13`](../../src/hardware/inventory/family.rs#L6-L13 "HardwareFamily")). Three questions are answered from it:

- `present` says whether any listed device belongs to a family ([`src/hardware/inventory/present.rs:27-29`](../../src/hardware/inventory/present.rs#L27-L29 "present")). The spawn plan asks it before starting a driver.
- `family_driver` names the driver binary for a family ([`src/hardware/inventory/driver.rs:22-48`](../../src/hardware/inventory/driver.rs#L22-L48 "family_driver")). `DisplayBga` has none on purpose: the Bochs capsule re-modes the adapter and would destroy the firmware scanout.
- `support_state` rates each family from `EnumerateOnly` to `DataPath` ([`src/hardware/inventory/support.rs:26-39`](../../src/hardware/inventory/support.rs#L26-L39 "DataPath")), and `missing_path` names what a family still lacks ([`src/hardware/inventory/missing.rs:22-33`](../../src/hardware/inventory/missing.rs#L22-L33 "missing_path")).

## Drivers inside the kernel

One driver module stays in the kernel: PCI enumeration, through `init_pci` and `get_pci_manager` ([`src/drivers/mod.rs:27-29`](../../src/drivers/mod.rs#L27-L29 "pci")). The kernel drives no RNG device: `init_entropy` seeds the generator from the CPU random instruction, else the EFI_RNG_PROTOCOL seed of the firmware, else the TPM, and stops the boot when none of them answers ([`src/kernel_core/init/platform/entropy.rs:27-39`](../../src/kernel_core/init/platform/entropy.rs#L27-L39 "init_entropy")). The virtio-rng PCI function belongs to `capsule_driver_virtio_rng`, which claims it through the broker. The static checks fail if anything other than `pci`, `security`, `virtio_rng` or `mod.rs` appears under `src/drivers/`, through the `unexpected_drivers` test ([`nonos-ci/run-static-checks.sh:207-218`](../../nonos-ci/run-static-checks.sh#L207-L218 "unexpected_drivers")).

The other hardware code the [support matrix](../hardware/MATRIX.md) marks as kernel lives outside `src/drivers/`: the processor bring-up, the IOMMU, the TPM transport and the ACPI power button, which [Platform](platform.md) covers, and the firmware framebuffer, which [Display](display.md) covers. The Intel VMD bring-up is part of the PCI code in `src/drivers/pci` ([Intel VMD](storage/vmd.md)).

## What is not supported

- No native AMD or NVIDIA display driver. `classify_display` sorts display functions by vendor (`src/hardware/inventory/classify_display.rs`); those two families are enumerate-only, and for them `missing_path` says `native modeset and scanout driver` (`src/hardware/inventory/missing.rs`). The desktop draws through the firmware framebuffer instead. Intel graphics is dispatched to `driver_intel_display` (`src/hardware/inventory/driver.rs`), written and tested on the host and not yet signed.
- No SPI controller driver in `microkernel-full-gui`: `capsule_driver_spi` builds only in its own profile. The EHCI, OHCI and UHCI host drivers are carried ([USB and platform drivers](driver-capsules-usb-and-platform.md)).
- An Intel VMD function, `StorageVmd`, is listed and never spawned for ([`src/hardware/inventory/family.rs:20-22`](../../src/hardware/inventory/family.rs#L20-L22 "StorageVmd")). The PCI layer of the kernel brings up the drives behind it instead, untested on a machine with a VMD; [Intel VMD](storage/vmd.md) has the details.
- The 15 driver capsules `microkernel-full-gui` does not carry run on no machine that boots the standard image ([Driver capsules and images](driver-capsules.md)).
- No wired network on real hardware. Read from the code, `net.core` drops every frame received through the e1000, RTL8139 and RTL8169 drivers, so DHCP gets no lease through them; only virtio-net receives ([`userland/capsule_net_core/src/device/rx_batch.rs:65-67`](../../userland/capsule_net_core/src/device/rx_batch.rs#L65-L67 "batch_frames"), `batch_frames`). [Ethernet drivers](ethernet/README.md#the-receive-fault) has the cause.

## See also

- [Hardware](../hardware/README.md)
- [Support matrix](../hardware/MATRIX.md)
- [Reporting a machine](../hardware/report.md)
- [The hardware broker](../kernel/hardware-broker.md)
- [IOMMU](../kernel/iommu.md)
- [Broker ABI](../abi/broker.md)
- [Profiles](../build/profiles.md)
- [Boot modes](../install/boot-modes.md)
