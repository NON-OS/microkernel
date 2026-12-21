# Realtek RTL8822CE

The RTL8822CE driver [capsule](../../overview/glossary-boot-root-record.md#capsule) (`driver.rtl8822ce0`) runs the Wi-Fi function of the Realtek RTL8822CE PCIe card on 2.4 GHz, the same way the [RTL8821CE driver](rtl8821ce.md) does: it is that driver with the parts of the chip itself replaced, and every module that is the same for any rtw88 11ac PCIe chip is the RTL8821CE file, mounted by `#[path]`. [`src/main.rs:6`](../../../userland/capsule_driver_rtl8822ce/src/main.rs#L6 "path") [`src/main.rs:14`](../../../userland/capsule_driver_rtl8822ce/src/main.rs#L14 "assoc")

## What works

Nothing has been run on the card. The driver is proven on the host only, against a modelled register file, in `userland/rtl8822ce_proofs` [`rtl8822ce_proofs/README.md:8`](../../../userland/rtl8822ce_proofs/README.md#L8 "model"), with host mutants in `verification/host_mutants/rtl8822ce.json`. [`host_mutants/rtl8822ce.json:3`](../../../verification/host_mutants/rtl8822ce.json#L3 "name") [The real-hardware checklist](../../hardware/real-hardware-checklist-realtek-wifi.md#realtek-rtl8822ce-wi-fi) says how to give it its first run.

## Identity

The driver takes one PCI function: vendor 0x10EC, device 0xC822 or 0xC82F, the two ids Linux v6.12 rtw88 binds the chip by. [`constants/pci.rs:11`](../../../userland/capsule_driver_rtl8822ce/src/constants/pci.rs#L11 "RTL8822CE_DEVICE_IDS") The inventory of the kernel [`inventory/realtek_ids.rs:27`](../../../src/hardware/inventory/realtek_ids.rs#L27 "RTL8822CE_DEVICE_IDS") and the scope row of the broker [`broker/scope_table.rs:33`](../../../src/hardware/broker/scope_table.rs#L33 "rtl8822ce0") name the same two, and `kernel_proofs` holds the inventory to the list of the driver. [`inventory_ids/table_tests.rs:44`](../../../userland/kernel_proofs/src/inventory_ids/table_tests.rs#L44 "RTL8822CE_DEVICE_IDS") The kernel starts the capsule only when the boot PCI scan found one of them. [`drivers_wifi/rtl8822ce.rs:12`](../../../src/userspace/init/spawn_plan/drivers_wifi/rtl8822ce.rs#L12 "present") Its service is `driver.rtl8822ce0` on port 4264, reply port 4265. [`rtl8822ce_capsule/spawn.rs:24`](../../../src/hardware/rtl8822ce_capsule/spawn.rs#L24 "SERVICE_PORT") [`rtl8822ce_capsule/spawn.rs:26`](../../../src/hardware/rtl8822ce_capsule/spawn.rs#L26 "REPLY_PORT")

## Authority

The same mask as that of the RTL8821CE, 0xB8018 (IPC, Memory, Driver, DeviceEnum, Mmio, Dma), Debug optional; no Irq, no FileSystem, no Network. [`capsule_driver_rtl8822ce/Capsule.mk:21`](../../../userland/capsule_driver_rtl8822ce/Capsule.mk#L21 "CAPSULE_REQUIRED_CAPS") [`capsule_driver_rtl8822ce/Capsule.mk:24`](../../../userland/capsule_driver_rtl8822ce/Capsule.mk#L24 "CAPSULE_OPTIONAL_CAPS") The station address is drawn at random each boot; the efuse address is never read out. [`src/station.rs:25`](../../../userland/capsule_driver_rtl8821ce/src/station.rs#L25 "draw") [`capsule_driver_rtl8822ce/Capsule.mk:20`](../../../userland/capsule_driver_rtl8822ce/Capsule.mk#L20 "efuse")

## What it does not do yet

IQK, DPK, TX gain calibration, DIG, thermal power tracking, the power-by-rate and limit tables, and 5 GHz. [`docs/differences.md:33`](../../../userland/capsule_driver_rtl8822ce/docs/differences.md#L33 "IQK") The DAC calibration and the factory trims do run. [`src/main.rs:4`](../../../userland/capsule_driver_rtl8822ce/src/main.rs#L4 "DAC") The full list, and how the chip differs from the RTL8821CE, is in `userland/capsule_driver_rtl8822ce/docs/differences.md`.

## Licence

The register values and the PHY tables come from rtw88 (Linux v6.12), taken under its BSD-3-Clause option; the tables carry the Realtek notice. [`capsule_driver_rtl8822ce/README.md:51`](../../../userland/capsule_driver_rtl8822ce/README.md#L51 "BSD") The firmware, `rtw8822c_fw.bin` from linux-firmware, is the Realtek redistributable binary. [`firmware/README.md:3`](../../../userland/capsule_driver_rtl8822ce/firmware/README.md#L3 "Realtek")
