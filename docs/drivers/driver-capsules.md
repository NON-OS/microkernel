# Driver capsules and images

Which driver capsules a NONOS image carries, decided at build time by Cargo feature profiles, and a table of driver capsules in the tree with the endpoint each serves. A capsule the build profile of an image leaves out is not in that image at all, so no boot can start it ([`tools/nix/config.nix:109`](../../tools/nix/config.nix#L109 "profiles")). Part of [Drivers](README.md); how a carried driver is started is in [Starting a driver](starting-a-driver.md).

## Which drivers an image carries

Eighteen driver capsules have a Cargo feature (`Cargo.toml:150-168`) and a `Capsule.mk` that the build includes (`mk/20-build.mk:528-547`). The feature profiles decide which of them a kernel embeds:

- `microkernel-desktop-offline` (`Cargo.toml:538`) carries virtio-rng, virtio-blk, NVMe, AHCI, SDHCI, virtio-gpu, PS/2, xHCI, USB HID, USB mass storage and HD Audio.
- `microkernel-desktop-base` (`Cargo.toml:591`) adds virtio-net.
- `microkernel-full-gui` (`Cargo.toml:632`) adds e1000, RTL8139, RTL8169, iwlwifi, RTL8821CE, the I2C controller and I2C-HID.

The `profiles` table picks the set for each image ([`tools/nix/config.nix:109-157`](../../tools/nix/config.nix#L109-L157 "profiles")). The Standard and Hardened images build `microkernel-full-gui`. The Air-Gapped image builds it too and drops every feature in `networkFeatures`, which holds all six network drivers ([`tools/nix/config.nix:50-58`](../../tools/nix/config.nix#L50-L58 "networkFeatures")). The qemu and dev images build `microkernel-desktop-gui`, without the seven drivers `microkernel-full-gui` adds. The core image builds `microkernel-capsules`, which carries no driver capsule. [Profiles](../build/profiles.md) covers each image.

## Every driver capsule

Nine of the 28 directories are in the tree with their proofs but are not built into any image: they have no Cargo feature and no kernel spawn, and their `Capsule.mk`, where there is one, is not included by `mk/20-build.mk`.

| Capsule | Device class | Service | Built in | What it does |
|---|---|---|---|---|
| `capsule_driver_ahci` | SATA AHCI, Intel RST | `driver.ahci0` | desktop-offline | SATA disks behind an AHCI controller or Intel RST in RAID mode |
| `capsule_driver_ax88179` | USB Ethernet | `driver.ax88179_0` | its own profile, held | ASIX AX88179 and AX88178A Gigabit adapters on the USB hosts; host-proven, not booted |
| `capsule_driver_bga` | Display | none | no | Bochs Graphics Adapter mode set; parked, see [Display](display.md#bochs-bga) |
| `capsule_driver_cdc_ecm` | USB Ethernet | `driver.cdc_ecm0` | no | USB CDC Ethernet Control Model functions |
| `capsule_driver_cdc_ncm` | USB Ethernet | `driver.cdc_ncm0` | no | USB CDC Network Control Model functions |
| `capsule_driver_e1000` | Ethernet | `driver.e1000_0` | full-gui | Intel 8254x, polled |
| `capsule_driver_e1000e` | Ethernet | `driver.e1000e_0` | no | Intel 82574, 82583 and the I217, I218 and I219 PHYs |
| `capsule_driver_hda` | Audio | `driver.hda0` | desktop-offline | HD Audio controllers of any vendor, one output stream for `audio.server`, see [Audio](audio.md) |
| `capsule_driver_i2c_hid` | Input | `driver.i2c_hid0` | full-gui | HID over I2C touchpads, through `driver.i2c_pci0`, see [I2C-HID touchpads](input/i2c-hid.md) |
| `capsule_driver_i2c_pci` | I2C bus | `driver.i2c_pci0` | full-gui | DesignWare I2C controllers, Intel LPSS on PCI and the Intel and AMD ones ACPI declares, and the GPIO line of the touchpad |
| `capsule_driver_igc` | Ethernet | `driver.igc_0` | no | Intel I225 and I226 2.5 GbE |
| `capsule_driver_iwlwifi` | Wi-Fi | `driver.iwlwifi0` | full-gui | Intel Wi-Fi cards, see [Intel Wi-Fi](wifi/iwlwifi.md) |
| `capsule_driver_nvme` | Storage | `driver.nvme0` | desktop-offline | NVMe, the admin queue and one I/O queue pair |
| `capsule_driver_ps2_input` | Input | `driver.ps2_kbd0` | desktop-offline | i8042 keyboard and mouse, with keyboard layouts, see [PS/2 keyboard and mouse](input/ps2.md) |
| `capsule_driver_rndis` | USB Ethernet | `driver.rndis0` | no | USB RNDIS functions, as phones use for tethering |
| `capsule_driver_rtl8139` | Ethernet | `driver.rtl8139_0` | full-gui | Realtek RTL8139 Fast Ethernet over port I/O |
| `capsule_driver_rtl8153` | USB Ethernet | `driver.rtl8153_0` | no | Realtek RTL8153 and RTL8153B USB 3.0 Gigabit |
| `capsule_driver_rtl8169` | Ethernet | `driver.rtl8169_0` | full-gui | Realtek RTL8169, RTL8168, RTL8111, RTL810x and RTL8125, polled |
| `capsule_driver_rtl8821ce` | Wi-Fi | `driver.rtl8821ce0` | full-gui | Realtek RTL8821CE, see [Realtek RTL8821CE](wifi/rtl8821ce.md) |
| `capsule_driver_rtsx` | SD card reader | `driver.rtsx0` | no | Realtek RTS5227 and RTS522A PCIe card readers |
| `capsule_driver_sdhci` | SD host controller, Intel eMMC host | `driver.sdhci0` | desktop-offline | Intel eMMC on the block wire (moved unchanged from the AHCI capsule); SD cards are next. Not yet booted, and the installer cannot list its disk until `nonos_blk_client` speaks the block wire |
| `capsule_driver_usb_hid` | Input | `driver.usb_hid0` | desktop-offline | USB boot keyboards and mice, other HID interfaces as a tablet, and hubs, whose devices it does not reach yet |
| `capsule_driver_usb_msc` | Storage | `driver.usb_msc0` | desktop-offline | USB mass storage, bulk-only SCSI, through `driver.xhci0` |
| `capsule_driver_virtio_blk` | Storage | `driver.virtio_blk0` | desktop-offline | virtio block devices |
| `capsule_driver_virtio_gpu` | Display | `driver.virtio_gpu0` | desktop-offline | virtio GPU 2D scanout, see [Display](display.md#virtio-gpu) |
| `capsule_driver_virtio_net` | Ethernet | `driver.virtio_net0` | desktop-base | virtio network devices |
| `capsule_driver_virtio_rng` | Entropy | `driver.virtio_rng` | desktop-offline | virtio entropy device; the worked example in [Writing a driver](writing-a-driver.md) |
| `capsule_driver_xhci` | USB host | `driver.xhci0` | desktop-offline | USB 3 xHCI host controller for the USB class drivers |

"desktop-offline" and the others name the `microkernel-` feature profile that first carries the driver; each later profile keeps it.


## Limits

The two sections above predate most of the current tree. Counted with the commands below on 2026-12-14:

- `userland/` holds 67 `capsule_driver_*` directories, not 28; the table lists 28 of them.
- `Cargo.toml` defines 65 `nonos-capsule-driver-*` features, not eighteen, and `mk/20-build.mk` includes 64 driver `Capsule.mk` files. The line numbers quoted above for `Cargo.toml` no longer point at these features; `microkernel-full-gui` starts at line 1270 ([`Cargo.toml:1270`](../../Cargo.toml#L1270 "microkernel-full-gui")).
- `microkernel-full-gui` now names e1000e, igc, CDC ECM, CDC NCM, RNDIS and BGA, which the table marks "no" ([`Cargo.toml:1279`](../../Cargo.toml#L1279 "nonos-capsule-driver-e1000e"), [`Cargo.toml:1287`](../../Cargo.toml#L1287 "nonos-capsule-driver-bga")). The Standard image builds that profile ([`tools/nix/config.nix:114`](../../tools/nix/config.nix#L114 "microkernel-full-gui")).

For what the Standard image carries today, trust `matrix_check`, which reads the image features from the tree, and the [support matrix](../hardware/MATRIX.md) it holds, over the table above.

## Check it yourself

```
ls -d userland/capsule_driver_* | wc -l
grep -c '^nonos-capsule-driver-[a-z0-9-]* *=' Cargo.toml
grep -c 'capsule_driver_.*Capsule.mk' mk/20-build.mk
python3 tools/matrix_check/matrix_check.py
```
