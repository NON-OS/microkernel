# Platform controller ids: claims and how to read them

What NONOS claims about these ids, and how each table is laid out.

## What NONOS claims

Checked against the drivers on 27 October 2026, by how each matches:

| Function | How NONOS matches it | Every platform below claimed? |
|---|---|---|
| xHCI (PCH, SoC, AMD FCH and PROM21, Thunderbolt/USB4 TCSS) | class 0c/03/30, any vendor (`capsule_driver_xhci`, broker scope) | Yes |
| HD Audio | class 04/03 from any vendor, 04/01 from Intel (`capsule_driver_hda`) | Yes for the codec path. Intel 04/03/80 is claimed as 04/03; the microphones of a DSP-only machine need SOF, which NONOS does not have |
| SATA AHCI | class 01/06, any vendor (`capsule_driver_ahci`) | Yes |
| NVMe | class 01/08/02, any vendor (`capsule_driver_nvme`) | Yes |
| Intel LPSS I2C | id table with the clock of each family (`capsule_driver_i2c_pci`, `src/hardware/inventory/i2c_host.rs`) | Yes, Cannon Lake to Lunar Lake since 27 October 2026; others through the unlisted gate |
| AMD DesignWare I2C | ACPI AMDI0010 | Yes |
| SMBus | Intel class 0c/05 with an I/O BAR (`capsule_driver_smbus`) | Intel yes; AMD FCH 1022:790b no |
| Intel VMD | kernel id table, Linux `vmd` ids (`src/drivers/pci/vmd/domain/ids.rs`) | Yes, but for 28c1; never run on a VMD machine |
| AMD ACP | none | No |
| Intel Touch Host Controller (Lunar Lake a848/a84a) | none | No |

## How to read this

- **What a source proves.** When a cell cites a Linux driver, that driver id table or its comments name the id and the platform. When a cell cites only [pci.ids][ids], the id exists and has that name in the community database, but no driver table ties it to a platform. Where the name in pci.ids and the name in Linux disagree, the row says so.
- **UNVERIFIED** marks any id or platform mapping could not be confirmed in a primary source.
- **Class codes** are base/sub/prog-if:
  - xHCI is `0c/03/30`.
  - AHCI is `01/06/01`.
  - VMD is `01/04/00` (RAID). Linux-hardware files 9a0b/467f/a77f under "Storage/raid" in [DevicePopulation][lhwpop].
  - Intel LPSS I2C is `0c/80/00`. Linux-hardware files a0e8/51e8 under "Serial bus controller".
  - SMBus is `0c/05/00`.
  - AMD ACP is `04/80/00`. Linux-hardware files 1022:15e2 under "Multimedia controller".
  - None of the drivers below match on the I2C, VMD or ACP class codes, so those three are UNVERIFIED as exact prog-if values.
- **Intel HD Audio (HDA): one id, three class codes.** Intel HDA uses the same PCI device id whether the audio DSP is on or off. Firmware sets the class code, and Linux decides from it ([intel-dsp-config.c][dspcfg], `snd_intel_dsp_driver_probe`):
  - `04/03/00` means no DSP, so the legacy `snd-hda-intel` driver is used.
  - `04/01/00` means a DSP is present and may be needed for digital microphones (DMIC) or SSP. SOF (Sound Open Firmware) or AVS is used.
  - `04/03/80` means either driver may be used.
  - So the tables below give one HDA id per platform. "DSP/SOF function" is a class-code state of that one function, not a separate PCI function.
- **Intel I2C.** Intel LPSS (Low Power Subsystem) I2C functions are bound by the MFD driver `intel-lpss-pci` ([intel-lpss-pci.c][lpss]). It creates `i2c_designware` platform children. `i2c-designware-pcidrv.c` only covers Medfield, Merrifield, Baytrail and similar ([i2c-designware-pcidrv.c][dwpci]).
- **AMD I2C is not PCI.** It is the ACPI devices `AMDI0010` and `AMDI0019` (`AMD0010` on older parts), bound by `i2c-designware-platdrv` ([platdrv][dwplat]). Clock setup is in [acpi_apd.c][apd].
- **xHCI binds by class.** `xhci-pci` matches every `0c/03/30` function. Its named ids exist only for quirks ([xhci-pci.c][xhci]). Missing ids below do not mean "unsupported".

[ids]: https://pci-ids.ucw.cz/v2.2/pci.ids
[xhci]: https://github.com/torvalds/linux/blob/master/drivers/usb/host/xhci-pci.c
[dspcfg]: https://github.com/torvalds/linux/blob/master/sound/hda/core/intel-dsp-config.c
[lpss]: https://github.com/torvalds/linux/blob/master/drivers/mfd/intel-lpss-pci.c
[dwpci]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-designware-pcidrv.c
[dwplat]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-designware-platdrv.c
[apd]: https://github.com/torvalds/linux/blob/master/drivers/acpi/acpi_apd.c
[lhwpop]: https://github.com/linuxhw/DevicePopulation
