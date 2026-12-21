# Platform controller ids: Intel xHCI, HD Audio and SATA

The Intel xHCI, HD Audio and SATA AHCI functions, platform by platform.

## Intel

### xHCI (PCH or SoC standalone, and TCSS / Thunderbolt 4 / USB4)

NONOS claims every one of these by class 0c/03/30, not by id ([`scope_hosts.rs:36`](../../src/hardware/broker/scope_hosts.rs#L36 "Class")).

| Platform | Function | vendor:device | Class | Source |
|---|---|---|---|---|
| Coffee Lake-S/H (300-series PCH, CNL-H) | PCH xHCI | 8086:a36d | 0c/03/30 | [pci.ids][ids] ("300/C240 Series ... USB 3.1 xHCI") |
| Whiskey Lake / CNL-U (CNP-LP) | PCH xHCI | 8086:9ded | 0c/03/30 | [pci.ids][ids] |
| Comet Lake-U (400 On-Package) | PCH xHCI | 8086:02ed | 0c/03/30 | [pci.ids][ids] |
| Comet Lake-H/S (400 series) | PCH xHCI | 8086:06ed | 0c/03/30 | [pci.ids][ids] |
| Comet Lake B460/H410 (CML-V PCH) | PCH xHCI | 8086:a3af | 0c/03/30 | [xhci-pci.c][xhci] `COMET_LAKE_XHCI 0xa3af`; [pci.ids][ids] |
| Ice Lake-U/Y | PCH xHCI | 8086:34ed | 0c/03/30 | [pci.ids][ids] |
| Ice Lake-U/Y | TCSS (TBT3) xHCI | 8086:8a13 | 0c/03/30 | [xhci-pci.c][xhci] `ICE_LAKE_XHCI 0x8a13` |
| Tiger Lake-UP3/UP4 | PCH xHCI | 8086:a0ed | 0c/03/30 | [xhci-pci.c][xhci] `TIGER_LAKE_PCH_XHCI` |
| Tiger Lake-UP3/UP4 | TCSS (TBT4) xHCI | 8086:9a13 | 0c/03/30 | [xhci-pci.c][xhci] `TIGER_LAKE_XHCI` |
| Tiger Lake-H (500 series PCH) | PCH xHCI | 8086:43ed | 0c/03/30 | [pci.ids][ids] |
| Tiger Lake-H | TCSS xHCI | 8086:9a17 | 0c/03/30 | [pci.ids][ids] |
| Alder Lake-S (600 series) | PCH xHCI | 8086:7ae0 | 0c/03/30 | [pci.ids][ids] |
| Alder Lake-P/U and Raptor Lake-P/U/H (shared PCH-P die) | PCH xHCI | 8086:51ed | 0c/03/30 | [xhci-pci.c][xhci] `ALDER_LAKE_PCH_XHCI`. That RPL-P reuses it is UNVERIFIED: pci.ids names it only "Alder Lake PCH". |
| Alder Lake-P | TCSS (TBT4) xHCI | 8086:461e | 0c/03/30 | [pci.ids][ids]. Its NHI 463e/466d is in [nhi.h][nhi]. |
| Alder Lake-N | PCH xHCI | 8086:54ed | 0c/03/30 | [xhci-pci.c][xhci] `ALDER_LAKE_N_PCH_XHCI` |
| Alder Lake-N | SoC xHCI | 8086:464e | 0c/03/30 | [pci.ids][ids] |
| Raptor Lake-S (700 series) | PCH xHCI | 8086:7a60 | 0c/03/30 | [pci.ids][ids] |
| Raptor Lake-P | TCSS (TBT4) xHCI | 8086:a71e | 0c/03/30 | [pci.ids][ids]. Its NHI a73e/a76d is in [nhi.h][nhi]. |
| Meteor Lake-H/U | SoC xHCI | 8086:7e7d | 0c/03/30 | [pci.ids][ids] |
| Meteor Lake-H/U (and Arrow Lake, see note 1) | TCSS xHCI | 8086:7ec0 | 0c/03/30 | [pci.ids][ids] ("Core Ultra 200 Series Processors USB xHCI"). Linux [nhi.h][nhi] names the sibling NHI 0x7ec2 `MTL_P_NHI0`. |
| Arrow Lake-S (800 series PCH) | PCH xHCI | 8086:7f6e | 0c/03/30 | [pci.ids][ids] |
| Arrow Lake-H/U | SoC "standalone" xHCI | 8086:777d | 0c/03/30 | [pci.ids][ids]. The platform is inferred from the 77xx block, which [intel-lpss-pci.c][lpss] labels ARL-H. |
| Arrow Lake-H/S | TCSS xHCI | 8086:7ec0 (UNVERIFIED) | 0c/03/30 | See note 1 |
| Lunar Lake | SoC standalone xHCI | 8086:a87d | 0c/03/30 | [pci.ids][ids] |
| Lunar Lake | TCSS xHCI | 8086:a831 | 0c/03/30 | [pci.ids][ids]. Its NHI a833/a834 is in [nhi.h][nhi] `LNL_NHI0/1`. |
| Discrete Thunderbolt 4/5 (Maple Ridge, Barlow Ridge) | xHCI / NHI | 8086:1138 (Maple Ridge xHCI); NHI 5781/5784 (Barlow Ridge) | 0c/03/30 | [xhci-pci.c][xhci]; [nhi.h][nhi] |

Note 1: pci.ids now labels 7ec0–7ec7 "Core Ultra 200 Series Processors". Linux names that block MTL-P. Arrow Lake-H is built from the Meteor Lake SoC lineage, so sharing is plausible. No lspci from an Arrow Lake machine showing 7ec0 was found, so it is UNVERIFIED.

### HD Audio (same id whether HDA or SOF; DSP state is in the class code)

NONOS claims these by class: 04/03 from any vendor and 04/01 from Intel ([`scope_rows.rs:53-55`](../../src/hardware/broker/scope_rows.rs#L53-L55 "HDA")).

| Platform | vendor:device | Class options | Linux default when DSP class is set | Source |
|---|---|---|---|---|
| Coffee Lake (CNL-H PCH) | 8086:a348 | 04/03/00 or 04/01/00 | SOF only if DMIC or SoundWire is present | [hda intel.c][hda] `HDA_CNL_H`; [intel-dsp-config.c][dspcfg] |
| Whiskey/Cannon Lake-LP | 8086:9dc8 | same | SOF if DMIC/SoundWire | [hda][hda]; [dspcfg][dspcfg] |
| Comet Lake-LP | 8086:02c8 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Comet Lake-H | 8086:06c8 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Comet Lake-S / CML-V | 8086:a3f0 | 04/03/00 | legacy | [hda][hda] `HDA_CML_S` |
| Ice Lake-LP | 8086:34c8 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Tiger Lake-LP | 8086:a0c8 | same | SOF if DMIC/SoundWire | [hda][hda]; [dspcfg][dspcfg] |
| Tiger Lake-H | 8086:43c8 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Alder Lake-S | 8086:7ad0 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Alder Lake-P / -PS / -PX / -M | 8086:51c8 / 51c9 / 51cd / 51cc | same | SOF if DMIC/SoundWire | [hda][hda] |
| Alder Lake-N | 8086:54c8 | same | SOF if DMIC/SoundWire | [hda][hda] |
| Raptor Lake-S (700 PCH) | 8086:7a50 | same | SOF if DMIC/SoundWire | [hda][hda] `HDA_RPL_S` |
| Raptor Lake-P/U/H | 8086:51ca, 51cb (M: 51ce, PX: 51cf) | same | SOF if DMIC/SoundWire | [hda][hda] `HDA_RPL_P_0/1` |
| Meteor Lake-H/U | 8086:7e28 | same | SOF if DMIC/SoundWire; firmware `intel/sof-ipc4/mtl/sof-mtl.ri` | [hda][hda] `HDA_MTL`; [pci-mtl.c][sofmtl] |
| Arrow Lake-S (800 PCH "ACE") | 8086:7f50 | same | SOF `intel/sof-ipc4/arl-s/sof-arl-s.ri` | [hda][hda] `HDA_ARL_S`; [pci-mtl.c][sofmtl] |
| Arrow Lake-H/U | 8086:7728 | same | SOF `intel/sof-ipc4/arl/sof-arl.ri` | [hda][hda] `HDA_ARL`; [pci-mtl.c][sofmtl] |
| Lunar Lake | 8086:a828 | same | SOF `intel/sof-ipc4/lnl/sof-lnl.ri` | [hda][hda] `HDA_LNL_P`; [pci-lnl.c][soflnl] |

Linux-hardware labels a0c8, 34c8 and a348 "cAVS" or "Smart Sound". That reflects the class most often seen in probes: OEM laptops with DMIC ship the 04/01 class ([DevicePopulation][lhwpop]).

### SATA AHCI

NONOS claims these by class 01/06 ([`scope_rows.rs:30`](../../src/hardware/broker/scope_rows.rs#L30 "AHCI")).

| Platform | vendor:device (AHCI) | RAID-mode ids | Source |
|---|---|---|---|
| Coffee Lake (300 series) | 8086:a352 (desktop), a353 (mobile) | a355/a356/a357, a35e (Optane) | [pci.ids][ids]; [ahci.c][ahci] lists a356 as "Cannon Lake PCH-H RAID" |
| Whiskey/CNL-LP | 8086:9dd3 | - | [ahci.c][ahci] "Cannon Lake PCH-LP AHCI" |
| Comet Lake-U | 8086:02d3 | 02d5/02d7 | [ahci.c][ahci] "Comet Lake PCH-U AHCI" |
| Comet Lake-H/S | 8086:06d2/06d3 | 06d5/06d7, 06de | [pci.ids][ids]; [ahci.c][ahci] (06d6, 06d7) |
| Ice Lake-LP | 8086:34d3 | - | [ahci.c][ahci] |
| Tiger Lake-LP | 8086:a0d3 | a0d5/a0d7 | [pci.ids][ids] |
| Tiger Lake-H (500 series) | 8086:43d2/43d3 | 43d4–43d7 | [pci.ids][ids]; [ahci.c][ahci] |
| Alder Lake-S | 8086:7ae2 | - | [pci.ids][ids] |
| Alder Lake-P / RPL-P | 8086:51d3 | - | [pci.ids][ids] |
| Alder Lake-N | 8086:54d3 | - | [pci.ids][ids] |
| Raptor Lake-S | 8086:7a62 | - | [pci.ids][ids] |
| Meteor Lake | none found in pci.ids or ahci.c (UNVERIFIED whether the SoC has SATA at all) | (|) |
| Arrow Lake-S (800 series) | 8086:7f62 | 7f66 | [pci.ids][ids] |
| Arrow Lake-H | 8086:7763 | 7767 | [pci.ids][ids] ("200H/200V"; the H/V split is UNVERIFIED) |
| Lunar Lake | none found | (|) |

Any `01/06/01` function binds `ahci` by class ([ahci.c][ahci], `PCI_CLASS_STORAGE_SATA_AHCI`). The per-id entries add only quirks and RAID-mode ids.

[ids]: https://pci-ids.ucw.cz/v2.2/pci.ids
[xhci]: https://github.com/torvalds/linux/blob/master/drivers/usb/host/xhci-pci.c
[nhi]: https://github.com/torvalds/linux/blob/master/drivers/thunderbolt/nhi.h
[hda]: https://github.com/torvalds/linux/blob/master/sound/hda/controllers/intel.c
[dspcfg]: https://github.com/torvalds/linux/blob/master/sound/hda/core/intel-dsp-config.c
[sofmtl]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/intel/pci-mtl.c
[soflnl]: https://github.com/torvalds/linux/blob/master/sound/soc/sof/intel/pci-lnl.c
[ahci]: https://github.com/torvalds/linux/blob/master/drivers/ata/ahci.c
[lpss]: https://github.com/torvalds/linux/blob/master/drivers/mfd/intel-lpss-pci.c
[lhwpop]: https://github.com/linuxhw/DevicePopulation
