# Platform controller ids: Intel I2C, SMBus and VMD

The Intel I2C, SMBus and VMD functions, platform by platform.

## I2C (Intel LPSS DesignWare, bound by intel-lpss-pci)

The NONOS I2C driver names each family and its clock by id ([`device_info.rs:61`](../../userland/capsule_driver_i2c_pci/src/constants/device_info.rs#L61 "0x7E78")).

| Platform | I2C function ids (I2C0..I2C5 or more) | Source |
|---|---|---|
| CNL-H (300 series) | 8086:a368, a369, a36a, a36b | [lpss][lpss] "CNL-H" |
| CNL-LP | 8086:9de8–9deb, 9dc5, 9dc6 | [lpss][lpss] "CNL-LP" |
| CML-LP | 8086:02e8–02eb, 02c5, 02c6 | [lpss][lpss] "CML-LP" |
| CML-H | 8086:06e8–06eb | [lpss][lpss] "CML-H" |
| CML-V | 8086:a3e0–a3e3 | [lpss][lpss] "CML-V" |
| ICL-LP | 8086:34e8–34eb, 34c5, 34c6 | [lpss][lpss] "ICL-LP" |
| TGL-LP | 8086:a0e8–a0eb, a0c5, a0c6, a0d8, a0d9 | [lpss][lpss] "TGL-LP" |
| TGL-H | 8086:43e8–43eb, 43ad, 43ae, 43d8 | [lpss][lpss] "TGL-H" |
| ADL-S | 8086:7acc–7acf, 7afc, 7afd | [lpss][lpss] "ADL-S" |
| ADL-P (and RPL-P, same PCH; UNVERIFIED) | 8086:51e8–51eb, 51c5, 51c6, 51d8, 51d9 | [lpss][lpss] "ADL-P" |
| ADL-M / ADL-N | 8086:54e8–54eb, 54c5, 54c6 | [lpss][lpss] "ADL-M". That ADL-N shares these is UNVERIFIED. |
| RPL-S | 8086:7a4c–7a4f, 7a7c, 7a7d | [lpss][lpss] "RPL-S" |
| MTL-P | 8086:7e78–7e7b, 7e50, 7e51 | [lpss][lpss] "MTL-P" |
| ARL-S (800 PCH, which Linux calls "MTP-S") | 8086:7f4c–7f4f, 7f7a, 7f7b | [lpss][lpss] "MTP-S"; [pci.ids][ids] "800 Series Chipset Family I2C" |
| ARL-H | 8086:7778–777b, 7750, 7751 | [lpss][lpss] "ARL-H" |
| LNL-M | 8086:a878–a87b, a850, a851 | [lpss][lpss] "LNL-M" |
| LNL (touch path) | 8086:a848, a84a (THC QuickI2C) | [quicki2c-dev.h][thc]. Lunar Lake touchpads may sit behind the Touch Host Controller instead of LPSS (UNVERIFIED which OEMs do this). |
| AMD (all of Raven…Strix) | not PCI: ACPI `AMDI0010` (`AMDI0019` with arbitration semaphore) | [platdrv][dwplat]; [acpi_apd.c][apd] |

## SMBus (i2c-i801)

NONOS claims Intel class 0c/05 for its SMBus driver ([`scope_table.rs:51`](../../src/hardware/broker/scope_table.rs#L51 "driver.smbus0")).

| Platform | vendor:device | Source |
|---|---|---|
| Cannon Lake-H (300) | 8086:a323 | [i2c-i801.c][i801] header table |
| Cannon Lake-LP | 8086:9da3 | [i801][i801] |
| Comet Lake (LP) | 8086:02a3 | [i801][i801] |
| Comet Lake-H | 8086:06a3 | [i801][i801] |
| Comet Lake-V | 8086:a3a3 | [i801][i801] |
| Ice Lake-LP | 8086:34a3 | [i801][i801] |
| Tiger Lake-LP / -H | 8086:a0a3 / 43a3 | [i801][i801] |
| Alder Lake-S / -P / -M (N) | 8086:7aa3 / 51a3 / 54a3 | [i801][i801] |
| Raptor Lake-S | 8086:7a23 | [i801][i801] |
| Meteor Lake-P / SoC-S / PCH-S (800 series, used with ARL-S) | 8086:7e22 / ae22 / 7f23 | [i801][i801] |
| Arrow Lake-H | 8086:7722 | [i801][i801] |
| Lunar Lake | 8086:a822 (pci.ids) | **Not in the i2c-i801 id table on master** ([i801][i801]; [pci.ids][ids]) |
| AMD FCH (Raven…Strix, AM5) | 1022:790b | `i2c-piix4`, `PCI_DEVICE_ID_AMD_KERNCZ_SMBUS` ([pci_ids.h][pciidsh]; [i2c-piix4.c][piix4]). That every listed AMD platform uses 790b is UNVERIFIED. |

## VMD (Intel Volume Management Device, bound by `vmd`)

The kernel table holds 201d, 28c0 and every client id below; 28c1 is left out and 09ab is no VMD ([`vmd/domain/ids.rs:26-29`](../../src/drivers/pci/vmd/domain/ids.rs#L26-L29 "VMD_DEVICE_IDS")).

| vendor:device | Platform | Source |
|---|---|---|
| 8086:9a0b | Tiger Lake | [vmd.c][vmd] `VMD_9A0B` (client feats). Platform from [pci.ids][ids] "Volume Management Device NVMe RAID Controller" plus the TGL 9axx block (UNVERIFIED). |
| 8086:4c3d | Rocket Lake-S (500 series): UNVERIFIED | [vmd.c][vmd] |
| 8086:467f | Alder Lake | [vmd.c][vmd]. ADL platform inferred from the 46xx block (UNVERIFIED). |
| 8086:a77f | Raptor Lake ("RST Volume Management Device Controller") | [vmd.c][vmd]; [pci.ids][ids]. P vs S is UNVERIFIED. |
| 8086:7d0b | Meteor Lake / Arrow Lake-H / (Lunar Lake?) | [vmd.c][vmd] (`VMD_FEAT_INTERRUPT_QUIRK`); [pci.ids][ids] "Core Ultra 200H/200V ... VMD". Lunar Lake use is UNVERIFIED. |
| 8086:ad0b | Arrow Lake-S | [vmd.c][vmd]; [pci.ids][ids] "Core Ultra 200 Series Processors VMD" |
| 8086:b60b, b06f, b07f, d70b, d73b | Panther Lake / Nova Lake and later (outside scope) | [vmd.c][vmd]; [pci.ids][ids] d70b "Series 4" |
| 8086:09ab | Placeholder "RST VMD Managed Controller" seen when VMD hides the NVMe (system-peripheral class); no driver | [pci.ids][ids]; [DevicePopulation][lhwpop] files it under "System peripheral" |

Prevalence: see mainstream.md, storage section.

[ids]: https://pci-ids.ucw.cz/v2.2/pci.ids
[lpss]: https://github.com/torvalds/linux/blob/master/drivers/mfd/intel-lpss-pci.c
[dwplat]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-designware-platdrv.c
[apd]: https://github.com/torvalds/linux/blob/master/drivers/acpi/acpi_apd.c
[thc]: https://github.com/torvalds/linux/blob/master/drivers/hid/intel-thc-hid/intel-quicki2c/quicki2c-dev.h
[i801]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-i801.c
[piix4]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-piix4.c
[pciidsh]: https://github.com/torvalds/linux/blob/master/include/linux/pci_ids.h
[vmd]: https://github.com/torvalds/linux/blob/master/drivers/pci/controller/vmd.c
[lhwpop]: https://github.com/linuxhw/DevicePopulation
