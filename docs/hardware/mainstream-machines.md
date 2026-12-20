# Mainstream hardware: reference machines and firmware licences

What each reference machine gets from NONOS today, and the licences of the firmware it needs.

## What the reference machines get

The four reference machines NONOS is tested on, their parts from the vendors' spec sheets, and what NONOS gives each today. One-page bring-up plans are in [Bring-up plans](bring-up/README.md).

| Machine | Picture | Keyboard, touchpad | Disk | Network | Sound |
|---|---|---|---|---|---|
| Intel laptop: ThinkPad T14 Gen 5 Intel (Meteor Lake) | GOP | PS/2; I2C-HID on LPSS 7e78 (host-proven) | NVMe | I219-LM (host-proven); AX211 on 7e40 refused (no firmware), BE200 in progress | HDA codec; the array microphone needs SOF (none) |
| AMD laptop: ThinkPad T14 Gen 4 AMD (Phoenix) | GOP | PS/2; I2C-HID on AMDI0010 (host-proven) | NVMe | RTL8111 (host-proven); MT7922 (none) | HDA codec; microphone needs ACP (none) |
| Desktop board: ASRock B650M Pro RS WiFi, ROG STRIX B760-F | GOP | USB | NVMe, SATA | RTL8125 or Intel 2.5 GbE (host-proven) | HDA ALC897; the ALC4080 of the B760-F may be USB audio (unverified) |
| Mini PC: ASUS NUC 15 Pro (Arrow Lake-H) | GOP | USB | NVMe | I226-V (host-proven, in Standard); BE201 on 7740 in progress | HDA 8086:7728, codec unlisted |

Sources for the machines: Lenovo PSREF ([T14 Gen 5 Intel][t14g5i], [T14 Gen 4 AMD][t14g4a]), [ASRock B650M Pro RS WiFi manual][asrock], [ROG STRIX B760-F][rogb760], [ASUS NUC 15 Pro][nuc15].

## Firmware licences

| Firmware | Licence | In a NONOS image |
|---|---|---|
| Intel iwlwifi (linux-firmware `LICENCE.iwlwifi_firmware`) | Binary redistribution without modification allowed; the patent grant covers use with an OSI-approved open-source OS, which AGPL NONOS is | Yes: bundled in the driver, pinned in `scripts/baselines/upstream.sha256` |
| Realtek rtw88/rtw89 (`LICENCE.rtlwifi_firmware.txt`) | Same terms as the Intel | Yes for RTL8821CE |
| MediaTek MT7921/MT7922 (`LICENCE.mediatek`) | Redistribution allowed, "but not as part of the Linux kernel or in any other form which would require these files themselves to be covered by the terms of the GNU GPL or LGPL" | Not as the Intel firmware is shipped. A driver would need the firmware as a separate package outside the AGPL image; not yet decided |
| Qualcomm ath10k/ath11k/ath12k (`LICENSE.QualcommAtheros_ath10k`) | Binary redistribution allowed for use with Qualcomm chipsets only | Allowed with the notice; no driver yet |
| Intel SOF (`sof-bin`, `LICENCE.Intel`) | Redistributable; Intel DSPs run Intel-signed images | No driver yet |
| AMD ACP | None needed on consumer laptops | No driver yet |

Quoted clauses and links: [WHENCE], [Intel licence][liciwl], [MediaTek licence][licmtk], [Qualcomm licence][licqca], [SOF licence][soflic].

[WHENCE]: https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/WHENCE
[liciwl]: https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/LICENSES/LICENCE.iwlwifi_firmware
[licmtk]: https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/LICENSES/LICENCE.mediatek
[licqca]: https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/LICENSES/LICENSE.QualcommAtheros_ath10k
[soflic]: https://github.com/thesofproject/sof-bin/blob/main/LICENCE.Intel
[t14g5i]: https://psref.lenovo.com/syspool/Sys/PDF/ThinkPad/ThinkPad_T14_Gen_5_Intel/ThinkPad_T14_Gen_5_Intel_Spec.pdf
[t14g4a]: https://psref.lenovo.com/syspool/Sys/PDF/ThinkPad/ThinkPad_T14_Gen_4_AMD/ThinkPad_T14_Gen_4_AMD_Spec.pdf
[asrock]: https://download.asrock.com/Manual/B650M%20Pro%20RS%20WiFi.pdf
[rogb760]: https://rog.asus.com/motherboards/rog-strix/rog-strix-b760-f-gaming-wifi-model/spec/
[nuc15]: https://www.asus.com/displays-desktops/nucs/nuc-mini-pcs/asus-nuc-15-pro/techspec/
