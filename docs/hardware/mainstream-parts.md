# Mainstream hardware: part by part

How the shares are counted, then each class of part with its share and what NONOS does with it.

## How the shares are counted

The shares are the December 2025 Trends of linux-hardware.org, the share of probed machines that month, split into notebooks ([Notebook][trnb]) and desktops ([Desktop][trdt]). Only machines whose owners ran `hw-probe` under Linux are counted, so the figures lean to Linux-friendly and slightly older hardware, and they rank parts rather than measure the market. A share is the part share of its class: of the network controllers, of the sound controllers.

The NONOS column says what the code in this tree does, in four words:

- **Booted**: run on that part, on a real machine or the QEMU model of it, with a log in the tree.
- **Host-proven**: the driver is in the Standard image and its proof crate drives its real source against a model of the part; never run on the part.
- **Written**: a driver exists but no release image carries it.
- **None**: no driver.

Only one real machine has run NONOS 0.9.x so far, an Intel Gemini Lake laptop, hardware report of 6 October 2026 ([MATRIX.md](MATRIX.md)). Read "host-proven" as "should work, unknown until it boots on one".

## Wired Ethernet

| Part | Id | Share (Dec 2025) | NONOS |
|---|---|---|---|
| Realtek RTL8111/8168 | 10ec:8168 | 15.92% of notebooks, 24.61% of desktops | Host-proven (`capsule_driver_rtl8169`, [`pci.rs:34`](../../userland/capsule_driver_rtl8169/src/constants/pci.rs#L34 "0x8168")); QEMU has no model |
| Realtek RTL8125 2.5 GbE | 10ec:8125 | 10.71% of desktops | Host-proven, same driver |
| Realtek RTL8126 5 GbE | 10ec:8126 | 1.72% of desktops | None: left out of the rtl8169 table ([`pci.rs:29`](../../userland/capsule_driver_rtl8169/src/constants/pci.rs#L29 "0x8126")) |
| Intel I219 (e1000e) | 15bb/15bc, 15fb/15fc, 1a1e/1a1f, 0dc5-0dc8, 550a/550b, 57a0/57a1 | 2.02% of desktops, 1.27% of notebooks; the business-laptop NIC | Host-proven ([`ids.rs:48`](../../userland/capsule_driver_e1000e/src/constants/ids.rs#L48 "PCH_MTP")); booted on the QEMU 82574 with a DHCP lease ([evidence](../release-evidence/0.9.3/drivers/e1000e/)) |
| Intel I225-V, I226-V/LM (igc) | 8086:15f3, 125c, 125b | 2.41% and 1.87% of desktops; the ASUS NUC 15 Pro | Host-proven ([`pci.rs:26`](../../userland/capsule_driver_igc/src/constants/pci.rs#L26 "0x15F3")), in Standard since 27 October 2026 ([`Cargo.toml:317`](../../Cargo.toml#L317 "nonos-capsule-driver-igc")); no QEMU model |
| Realtek RTL8153 USB dongle | USB 0bda:8153 | 2.64% of notebooks | Written: `capsule_driver_rtl8153`, only in its own profile, not in Standard ([`Cargo.toml:856`](../../Cargo.toml#L856 "microkernel-driver-rtl8153")) |

Sources: [trnb], [trdt]. NONOS covers, host-proven, the parts behind about 26% of notebooks' and 45% of desktops' network controllers above; booted, none yet.

## Wi-Fi

| Part | Id | Share | NONOS |
|---|---|---|---|
| Intel AX211, AX201 on an SO platform (Alder and Raptor Lake CNVi) | 8086:51f0, 51f1, 54f0, 7a70, 7af0, 7f70 | 1.78% and 1.25% of notebooks | Host-proven (`capsule_driver_iwlwifi`, [`Cargo.toml:321`](../../Cargo.toml#L321 "nonos-capsule-driver-iwlwifi")), firmware bundled ([`transports.rs:44-46`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select/transports.rs#L44-L46 "0x7AF0")) |
| Intel AX210 discrete, AX211 on Meteor Lake | 8086:2725, 7e40 | 2.32% of desktops | Host-proven, firmware bundled (TY and MA images, [`carried.rs:31-32`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L31-L32 "TyGf")) |
| Intel AX200, AX201 on Comet, Ice and Tiger Lake | 8086:2723, 02f0, 06f0, a0f0 | 1.78% and 1.81% of notebooks | Host-proven, firmware bundled (Cc and Qu HR images, [`carried.rs:35-38`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L35-L38 "CcHr")); a 9560 (JF radio) has none |
| Intel BE200 discrete | 8086:272b | no Trends row yet | Host-proven, firmware bundled (Gl image, [`carried.rs:33`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L33 "GlFm")) |
| Intel BE201/BE202 CNVi (Arrow and Lunar Lake) | 8086:7740, a840 | no Trends row yet; the ASUS NUC 15 Pro | Host-proven, firmware bundled (Bz image, [`carried.rs:34`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L34 "BzFm")) |
| MediaTek MT7922 / RZ616, MT7921 / RZ608 | 14c3:0616, 7922, 7961, 0608 | 1.71% and 1.45% of notebooks | Host-proven (`capsule_driver_mt7921`, [`ids.rs:17`](../../userland/capsule_driver_mt7921/src/ids.rs#L17 "PCI_IDS"); in Standard, [`Cargo.toml:324`](../../Cargo.toml#L324 "nonos-capsule-driver-mt7921")). The firmware licence forbids building it into a GPL-covered work, so it comes as a separate package, pinned by digest ([`fw/package.rs:34`](../../userland/capsule_driver_mt7921/src/fw/package.rs#L34 "FILES")) |
| Realtek RTL8821CE | 10ec:c821 | 1.75% of notebooks | Booted on one real laptop (scan, join, DHCP, browser), hardware report of 6 October 2026 ([MATRIX.md](MATRIX.md)); in Standard ([`Cargo.toml:322`](../../Cargo.toml#L322 "nonos-capsule-driver-rtl8821ce")) |
| Realtek RTL8822CE | 10ec:c822, c82f | 1.57% of notebooks | Driver built, host-proven only ([`pci.rs:11`](../../userland/capsule_driver_rtl8822ce/src/constants/pci.rs#L11 "RTL8822CE_DEVICE_IDS"); in Standard, [`Cargo.toml:323`](../../Cargo.toml#L323 "nonos-capsule-driver-rtl8822ce")); never run on the card |
| Realtek RTL8852BE/CE | 10ec:b852, c852 | 1.27% of notebooks | RTL8852BE: driver built, host-proven only ([`ids.rs:10`](../../userland/capsule_driver_rtl8852be/src/ids.rs#L10 "RTL8852BE_DEVICE_IDS"); in Standard, [`Cargo.toml:325`](../../Cargo.toml#L325 "nonos-capsule-driver-rtl8852be")); never run on the card. RTL8852CE: none |
| Qualcomm QCA6174, QCA9377, WCN6855, WCN7850 | 168c:003e, 0042, 17cb:1103, 1107 | about 1% each | None |

Sources: [trnb], [trdt], the Linux iwlwifi device table ([iwldrv]).

## Storage

| Part | NONOS |
|---|---|
| NVMe, any vendor (class 01/08/02): half of notebook drives by connector | Booted on the one real laptop (installed to and booted from NVMe, [MATRIX.md](MATRIX.md)) |
| AHCI SATA (class 01/06) | Spawned on the QEMU q35 AHCI, the boot disk (`[DRIVER-AHCI] capsule spawned`, [`capsule_boot/run.rs:33`](../../src/userspace/init/capsule_boot/run.rs#L33 "capsule spawned"); rehearsal serial log) |
| Intel VMD/RST in front of NVMe: about 4.3% of Linux notebooks, roughly half of the Tiger and Alder Lake laptops that reached Linux | The kernel brings up the VMD domain itself ([`vmd/ensure.rs:30`](../../src/drivers/pci/vmd/ensure.rs#L30 "ensure")), never run on a VMD machine; the installer names every VMD and tells the person to switch to AHCI/NVMe ([`disks.rs:40`](../../userland/capsule_install/src/install/ui/screens/disks.rs#L40 "RAID"), [Intel VMD](../drivers/storage/vmd.md)) |
| eMMC (Intel SDHCI), SD readers | eMMC host-proven; QEMU lanes `emmc`, `sd` ([`lane_disks.py:42`](../../tools/nonos_qemu/lane_disks.py#L42 "emmc")) boot pending. Realtek rtsx readers: written ([`rtsx chip/id.rs:26`](../../userland/capsule_driver_rtsx/src/chip/id.rs#L26 "0x5209")), with no Cargo feature, so in no image |

Sources: [trnb], [trdt], [DevicePopulation][pop].

## USB

Every machine since 2018 has xHCI, matched by class (0c/03/30), so every PCH, SoC, AMD FCH and Thunderbolt/USB4 xHCI is claimed. The xHCI, USB HID, USB storage and hub drivers start on the xHCI of QEMU (the rehearsal serial log). Hubs and docks: `capsule_driver_usb_hub` is in Standard ([`Cargo.toml:338`](../../Cargo.toml#L338 "nonos-capsule-driver-usb-hub")), host-proven, with no QEMU lane run yet. USB4 and Thunderbolt tunnels (the PCIe devices of a dock) are not driven.

## Input

| Part | NONOS |
|---|---|
| PS/2 keyboard behind the embedded controller (most laptops) | Booted on QEMU and on the real laptop |
| I2C-HID touchpad on Intel LPSS I2C | Booted on the real laptop (Gemini Lake, hardware report of 6 October 2026); the LPSS ids run to Lunar Lake since 27 October 2026 ([`device_info.rs:65`](../../userland/capsule_driver_i2c_pci/src/constants/device_info.rs#L65 "0xA878")), host-proven |
| I2C-HID touchpad on AMD DesignWare I2C (ACPI AMDI0010) | Host-proven ([`src/arch/x86_64/acpi/hid_id.rs:42`](../../src/arch/x86_64/acpi/hid_id.rs#L42 "AMDI0010")), never run on an AMD laptop |
| Touchpad behind the Intel Touch Host Controller (Lunar Lake, a848/a84a) | None |
| USB keyboard and mouse | Booted on QEMU |

## Audio

| Path | Where | NONOS |
|---|---|---|
| HD Audio controller and codec (class 04/03): desktops, older laptops, headphone jacks | AMD 1022:15e3 is the single most common sound controller of notebooks (11.74%) | Booted on QEMU and on the real laptop |
| Intel SOF DSP (class 04/01, 04/03/80): the internal microphones and often speakers of most Intel laptops since 2019 | Tiger Lake Smart Sound 3.05%, Raptor Lake cAVS 2.41% of notebooks | None. HDA serves the codec where the firmware exposes it; the DSP path is not written |
| AMD ACP (1022:15e2): the internal microphones of Ryzen laptops | needs no firmware on consumer laptops | None: the HDA scope refuses it ([`hostile.rs:56`](../../userland/kernel_proofs/src/driver_scope/hostile.rs#L56 "admits")) |
| USB headsets and USB codecs on desktop boards | | `capsule_driver_usb_audio` in Standard ([`Cargo.toml:337`](../../Cargo.toml#L337 "nonos-capsule-driver-usb-audio")), QEMU lane `usb-audio` ([`lane_devices.py:24`](../../tools/nonos_qemu/lane_devices.py#L24 "usb-audio")) boot pending |

## Display

NONOS draws through the firmware GOP framebuffer on every Intel, AMD and NVIDIA GPU. The native Intel driver (Haswell to Raptor Lake) is held out of images until it runs on real hardware; native AMD and NVIDIA drivers are out of scope for this release. See [GPUs](gpu.md).

[trnb]: https://github.com/linuxhw/Trends/blob/master/Notebook/README.md
[trdt]: https://github.com/linuxhw/Trends/blob/master/Desktop/README.md
[pop]: https://github.com/linuxhw/DevicePopulation
[iwldrv]: https://github.com/torvalds/linux/blob/master/drivers/net/wireless/intel/iwlwifi/pcie/drv.c
