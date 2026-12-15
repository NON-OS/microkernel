# Wi-Fi chips with no driver

NONOS 0.9.2 has two Wi-Fi drivers, one for the Realtek RTL8821CE and one for Intel cards; this page shows how to tell whether your chip has a driver, names the chips the code knows have none, and lists what to use instead.

## How to tell

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  Chip["Wi-Fi chip on the PCI bus"] --> Answers{"a Wi-Fi driver answers"}
  Answers -- yes --> Stage{"stage"}
  Stage -- Ready --> Join["scan and join"]
  Stage -- NoAirPath --> Refused["card not supported yet"]
  Answers -- no --> Rule{"has_driver"}
  Rule -- no --> None["has no NONOS driver"]
  Rule -- yes --> NotStarted["driver did not start"]
```

Open Settings and read the Wi-Fi row. When a Wi-Fi driver answers, the row shows its stage. A card whose driver reaches `Ready` can scan and join. An Intel card the iwlwifi driver takes but cannot run stops at `NoAirPath`, shown as `card not supported yet; use Ethernet or USB Wi-Fi`; the cards that end there are listed on the [iwlwifi page](iwlwifi.md#which-cards-do-what).

When no Wi-Fi driver answers, the panel takes the first Wi-Fi chip on the PCI bus and asks `has_driver` whether NONOS has a driver for it ([`userland/capsule_settings/src/wifi/driver_ids.rs:27-48`](../../../userland/capsule_settings/src/wifi/driver_ids.rs#L27-L48 "has_driver"), `no_driver`). The row then reads one of these, with the vendor and device ids as four lowercase hex digits each:

| Wi-Fi row | What it means |
|---|---|
| `No Wi-Fi hardware found` | The PCI bus lists no Wi-Fi function. |
| `Wi-Fi chip` 14c3:7925 `has no NONOS driver; use Ethernet or USB Wi-Fi` | NONOS has no driver for this chip. No wait or reboot changes that. |
| `Wi-Fi driver did not start for` 10ec:b821 or 10ec:c821 | NONOS has a driver for this chip, but none is running: it did not start, it left, or the image carries no Wi-Fi driver, as in the `qemu` and air-gapped profiles. |

`has_driver` is a fixed list, not a look at the running image: it is true for two Realtek ids, 10ec:b821 and 10ec:c821, and for the Intel ids the iwlwifi driver takes, and false for every other vendor and every other Realtek id ([`userland/capsule_settings/src/wifi/driver_ids.rs:27-75`](../../../userland/capsule_settings/src/wifi/driver_ids.rs#L27-L75 "has_driver"), `has_driver`).

NONOS 0.9.2 has no driver for any USB Wi-Fi adapter. The `USB Wi-Fi` suggestion in these texts does not apply to this release.

## Chips the code names

The Settings tests hold these ids to `has_driver` returning false ([`userland/capsule_settings_proofs/src/tests/interface_driver_tests.rs:34-46`](../../../userland/capsule_settings_proofs/src/tests/interface_driver_tests.rs#L34-L46 "MT7915"), `has_driver`). The chip names follow the comment above them in that test, in its order:

| Chip | PCI vendor:device | Driver in 0.9.2 |
|---|---|---|
| MediaTek MT7915 | 14c3:7915 | none |
| MediaTek MT7925 | 14c3:7925 | none |
| Broadcom | 14e4:43a0 | none |
| Qualcomm, ath10k family | 168c:003e | none |
| Qualcomm, ath11k family | 17cb:1103 | none |
| Realtek RTL8822BE | 10ec:b822 | none |
| Realtek RTL8852AE | 10ec:8852 | none |
| Realtek RTL8852CE | 10ec:c852 | none |

The MediaTek MT7921 and MT7922 (14c3:7961, 7922, 0608, 0616, 7920 and 0b48:7922) have a driver since October 2026, host-proven only ([mt7921](mt7921.md)).

The same Realtek rule covers every other Realtek Wi-Fi chip, the RTL8852AE and RTL8852CE included: for vendor 10ec, only devices b821 and c821 (RTL8821CE), c822 and c82f ([RTL8822CE](rtl8822ce.md), host-proven only) and b852 and b85b ([RTL8852BE](rtl8852be.md), host-proven only) have a driver. Intel BE200 and BE201 (8086:272b, a840, 7740, 4d40) are taken by the iwlwifi driver since its BZ-family work, host-proven only ([iwlwifi.md](iwlwifi.md#be200-and-be201)).

No driver [capsule](../../overview/glossary-boot-root-record.md#capsule) for any of these chips exists in the tree.

## Firmware files are not drivers

The tree carries vendor firmware for several of these chips, and their presence does not mean support.

- The bootloader embeds firmware for the RTL8822B, RTL8822C, RTL8723D, RTL8851B and RTL8852A, B and C, and hands it to the kernel ([`nonos-bootloader/src/firmware/loader.rs:33-47`](../../../nonos-bootloader/src/firmware/loader.rs#L33-L47 "FIRMWARE_TABLE"), `FIRMWARE_TABLE`).
- The kernel finds a firmware entry the loader handed over by its `FirmwareType` with `get_firmware`, but nothing calls it, and no capsule reads those files through it ([`src/boot/firmware.rs:58-61`](../../../src/boot/firmware.rs#L58-L61 "get_firmware"), `get_firmware`).
- The Realtek files a driver links are `rtw8821c_fw.bin` ([`userland/capsule_driver_rtl8821ce/src/fwload/image.rs:13`](../../../userland/capsule_driver_rtl8821ce/src/fwload/image.rs#L13 "include_bytes"), `include_bytes`) `rtw8822c_fw.bin` (`userland/capsule_driver_rtl8822ce/src/fwload/image.rs`, `FW`) and `rtw8852b_fw-1.bin` (`userland/capsule_driver_rtl8852be/src/fw/mod.rs`, `IMAGE`).
- `nonos-bootloader/firmware/mediatek/mt7921e_fw.bin` and `mt7922_fw.bin` are empty files and stay so (`scripts/check_mediatek_firmware.py` fails otherwise); the MT7921 driver firmware is a package on the boot medium ([mt7921](mt7921.md#the-firmware-package)), and `nonos-bootloader/firmware/qualcomm/qca6174a-wifi.bin` is 57 bytes. No code reads any of them.

## What to use instead

On real hardware, 0.9.2 offers little here.

1. If the Wi-Fi card is a replaceable module, a Realtek RTL8821CE card (10ec:c821, or 10ec:b821). It is the only Wi-Fi chip with a hardware report for 0.9.2; read its [page](rtl8821ce.md) first.
2. In a virtual machine, the virtio network device, which the QEMU run targets attach; see [Ethernet drivers](../ethernet/README.md#virtio-net-in-a-virtual-machine).

Three routes that look possible are not available in 0.9.2:

- A wired port on the Intel 8254x, Realtek RTL8139 or Realtek RTL8169 family. Their drivers are in the image, but read from the code, `net.core` takes no received frame from them; see [the receive fault](../ethernet/README.md#the-receive-fault). The Intel I217, I218, I219, I225 and I226 drivers are in no image ([Intel Ethernet](../ethernet/intel.md)).
- USB tethering from a phone and USB Ethernet adapters. Capsules for CDC-ECM, CDC-NCM, RNDIS, the ASIX AX88179 and the Realtek RTL8153 exist in the tree, but no image includes them and the USB host driver does not serve the bulk transfer they need. The reasons are on the [USB networking page](../ethernet/usb-net.md).
- USB Wi-Fi adapters: no driver.

## Reporting your chip

If your machine has a Wi-Fi chip that is not on this page, send its PCI vendor and device ids with a hardware report; see [how to report a machine](../../hardware/report.md).

## See also

- [Wi-Fi drivers](README.md)
- [Intel iwlwifi](iwlwifi.md)
- [Ethernet drivers](../ethernet/README.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Report a machine](../../hardware/report.md)
- [Wi-Fi and networking for users](../../using/wifi-and-networking.md)
