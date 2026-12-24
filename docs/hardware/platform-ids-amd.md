# Platform controller ids: AMD

The controller functions of every AMD platform from Raven Ridge to Strix Point.

## AMD

### xHCI

NONOS claims every one of these by class 0c/03/30 ([`scope_hosts.rs:36`](../../src/hardware/broker/scope_hosts.rs#L36 "Class")).

| Platform | Function | vendor:device | Class | Source |
|---|---|---|---|---|
| Raven Ridge / Picasso (Ryzen 2000/3000 mobile, APU desktop) | SoC xHCI ×2 | 1022:15e0, 1022:15e1 | 0c/03/30 | [xhci-pci.c][xhci] `RAVEN_15E0/15E1`; [coreboot pci_ids.h][cb] `FAM17H_MODEL18H_XHCI0/1` |
| Raven2 / Dali / Pollock | SoC xHCI | 1022:15e5 | 0c/03/30 | [xhci-pci.c][xhci] `RAVEN2_XHCI`; [cb][cb] |
| Renoir / Lucienne / Cezanne / Barcelo | SoC xHCI (two functions, same id) | 1022:1639 | 0c/03/30 | [xhci-pci.c][xhci] `RENOIR_XHCI`; [pci.ids][ids] "Renoir/Cezanne USB 3.1" |
| Rembrandt (Ryzen 6000) | USB4-capable xHCI #1–#8 | 1022:161a, 161b, 161d, 161e, 15d6, 15d7, 161c, 161f | 0c/03/30 | [pci.ids][ids] "Rembrandt USB4 XHCI controller #n" |
| Rembrandt | USB4 NHI | 1022:162e, 162f | 0c/03/40 (UNVERIFIED) | [pci.ids][ids] |
| Phoenix / Hawk Point (Ryzen 7040/8040, 8000G) | SoC xHCI | 1022:15b9 confirmed as "AMD Family 19h USB XHCI Host Controller". 15ba, 15c0, 15c1 are UNVERIFIED (not in pci.ids, Linux or coreboot). | 0c/03/30 | [linux-hardware 1022:15b9][lh15b9] |
| Phoenix | USB4 NHI | 1022:15c4, 15c5 ("Phoenix USB4/Thunderbolt NHI"); 1668, 1669 ("Pink Sardine USB4 NHI") | - | [pci.ids][ids] |
| Phoenix2 | SoC xHCI | 1022:15bb, 15c2, 15c3 | 0c/03/30 | [pci.ids][ids] |
| Hawk Point | same SoC as Phoenix | GPU id differs (1002:1900/1901); xHCI ids assumed identical to Phoenix (UNVERIFIED |) | [pci.ids][ids] |
| Raphael / Granite Ridge (AM5 CPU) | CPU-integrated xHCI | 1022:15b6, 15b7 (USB 3.x), 15b8 (USB 2.0) | 0c/03/30 | [pci.ids][ids] "Raphael/Granite Ridge USB 3.1 xHCI" |
| AM5 600-series chipset (Promontory 21: B650/X670, A620) | chipset xHCI | 1022:43f7 (600 series), 43f9, 43fa (A620) | 0c/03/30 | [xhci-pci.c][xhci] `PROM21_XHCI_43F7/43F9/43FA`; [pci.ids][ids] |
| AM5 800-series chipset (X870/B850) | chipset xHCI | 1022:43fc, 43fd | 0c/03/30 | [xhci-pci.c][xhci] `PROM21_XHCI_43FC/43FD`; [pci.ids][ids] |
| AM4 500/300 chipset (for comparison) | chipset xHCI | 1022:43ee (500), 43ec (A520), 43b9/43ba/43bb/43bc (Promontory A) | 0c/03/30 | [xhci-pci.c][xhci]; [pci.ids][ids] |
| Strix Point (Ryzen AI 300) | SoC xHCI | 1022:151a, 151b, 151e, 151f | 0c/03/30 | [pci.ids][ids] "Strix USB 3.1 xHCI" |
| Strix Point | USB4 NHI | 1022:151c, 151d | - | [pci.ids][ids] |

### HD Audio (plain HDA; AMD has no DSP-mode HDA)

NONOS claims these by class 04/03 ([`scope_rows.rs:53-55`](../../src/hardware/broker/scope_rows.rs#L53-L55 "HDA")).

| Platform | Function | vendor:device | Class | Source |
|---|---|---|---|---|
| Raven → Strix Point, Raphael (all Zen APUs since Raven) | "Ryzen HD Audio Controller" (analog codec link) | 1022:15e3 | 04/03/00 | [hda intel.c][hda] `/* AMD Raven */ PCI_VDEVICE(AMD, 0x15e3)`. AM5 is shown by the X870E quirk on 15e3 in the same file. Strix is UNVERIFIED. |
| Raven / Picasso | iGPU HDMI/DP audio | 1002:15de | 04/03/00 | [pci.ids][ids] |
| Renoir / Cezanne | iGPU HDMI/DP audio | 1002:1637 | 04/03/00 | [pci.ids][ids] |
| Rembrandt / Phoenix / Raphael / Strix | iGPU HDMI/DP audio "Radeon High Definition Audio Controller" | 1002:1640 | 04/03/00 | [pci.ids][ids]. The per-platform mapping is UNVERIFIED. |
| AM4 Matisse / Vermeer (for comparison) | Starship/Matisse HDA | 1022:1487 | 04/03/00 | [hda][hda] |

### ACP (Audio Co-Processor): 1022:15e2, told apart by PCI revision

NONOS drives no ACP; the HDA scope refuses 1022:15e2 ([`hostile.rs:56`](../../userland/kernel_proofs/src/driver_scope/hostile.rs#L56 "admits")). All ACP generations use device id 1022:15e2 ([mach-config.h][machcfg] `ACP_PCI_DEV_ID 0x15E2`). The driver chosen depends on the revision byte.

| Platform | ACP rev | Linux driver (non-SOF) | SOF variant (only on DMI-listed machines) | Source |
|---|---|---|---|---|
| Raven / Picasso | 0x00 | `snd-pci-acp3x` (I2S) | - | [raven/pci-acp3x.c][raven] |
| Renoir / Cezanne | 0x01 | `snd-rn-pci-acp3x` (PDM DMIC); `snd-acp-pci` "acp_asoc_renoir" | `sof-rn.ri` (`ACP_RN_PCI_ID 0x01`) | [rn-pci-acp3x.c][rn]; [acp-pci.c][acppci]; [sof acp.h][sofacp]; [pci-rn.c][sofrn] |
| Van Gogh (Steam Deck) | 0x50 | - | `sof-vangogh` | [sof acp.h][sofacp] |
| Rembrandt (Yellow Carp) | 0x6f (0x60 also accepted) | `snd-acp6x` (yc) PDM DMIC | `sof-rmb.ri` | [yc pci-acp6x.c][yc]; [pci-rmb.c][sofrmb] |
| "RPL" in AMD driver = Raphael (desktop AM5) (expansion UNVERIFIED | 0x62 | `snd-acp6x` |) | [yc pci-acp6x.c][yc] (`case 0x62: /* RPL */`) |
| Phoenix / Hawk Point (Pink Sardine, ACP 6.3) | 0x63 | `snd-pci-ps` (PDM DMIC and SoundWire) | `sof-acp_6_3.ri` | [pci-ps.c][ps]; [acp63.h][acp63]; [pci-acp63.c][sofacp63] |
| Strix Point / Krackan / Strix Halo (ACP 7.0/7.1/7.2) | 0x70, 0x71, 0x72 | `snd-pci-ps` | `sof-acp_7_0.ri` | [pci-ps.c][ps]; [acp-config.c][acpcfg] (comments "Strix Point, ACP 7.0" and "Strix Point, ACP 7.2"); [pci-acp70.c][sofacp70] |

### SATA, SMBus, I2C, VMD on AMD

NONOS claims AHCI by class ([`scope_rows.rs:30`](../../src/hardware/broker/scope_rows.rs#L30 "AHCI")) and SMBus only from Intel ([`scope_table.rs:51`](../../src/hardware/broker/scope_table.rs#L51 "driver.smbus0")), so 1022:790b is not claimed; the kernel names AMDI0010 ([`src/arch/x86_64/acpi/hid_id.rs:42`](../../src/arch/x86_64/acpi/hid_id.rs#L42 "AMDI0010")).

| Platform | Class | vendor:device | Source |
|---|---|---|---|
| FCH (Raven…Cezanne laptops/APUs) | SATA AHCI | 1022:7901 | [ahci.c][ahci] (`PCI_VDEVICE(AMD, 0x7901)`); [pci.ids][ids] |
| AM5 600-series chipset (PROM21) | SATA AHCI | 1022:43f6 | [pci.ids][ids] "600 Series Chipset SATA Controller" |
| AM4 500 / 400 / 300 | SATA AHCI | 1022:43eb / 43c8 / 43b7 | [pci.ids][ids] |
| All | SMBus | 1022:790b (i2c-piix4) | [pci_ids.h][pciidsh] |
| All | I2C | ACPI AMDI0010 / AMDI0019, not PCI | [platdrv][dwplat] |
| All | VMD | none (AMD uses RAIDXpert2 on the chipset, not VMD) | [ASUS TUF B650 spec][tufb650] ("AMD RAIDXpert2 Technology") |

[ids]: https://pci-ids.ucw.cz/v2.2/pci.ids
[xhci]: https://github.com/torvalds/linux/blob/master/drivers/usb/host/xhci-pci.c
[hda]: https://github.com/torvalds/linux/blob/master/sound/hda/controllers/intel.c
[ahci]: https://github.com/torvalds/linux/blob/master/drivers/ata/ahci.c
[dwplat]: https://github.com/torvalds/linux/blob/master/drivers/i2c/busses/i2c-designware-platdrv.c
[pciidsh]: https://github.com/torvalds/linux/blob/master/include/linux/pci_ids.h
[machcfg]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/mach-config.h
[raven]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/raven/pci-acp3x.c
[rn]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/renoir/rn-pci-acp3x.c
[yc]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/yc/pci-acp6x.c
[ps]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/ps/pci-ps.c
[acp63]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/ps/acp63.h
[acppci]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/acp/acp-pci.c
[acpcfg]: https://github.com/torvalds/linux/blob/master/sound/soc/amd/acp-config.c
[sofacp]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/amd/acp.h
[sofrn]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/amd/pci-rn.c
[sofrmb]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/amd/pci-rmb.c
[sofacp63]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/amd/pci-acp63.c
[sofacp70]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/amd/pci-acp70.c
[cb]: https://github.com/coreboot/coreboot/blob/main/src/include/device/pci_ids.h
[lh15b9]: https://linux-hardware.org/?id=pci:1022-15b9
[tufb650]: https://www.asus.com/motherboards-components/motherboards/tuf-gaming/tuf-gaming-b650-plus-wifi/techspec/
