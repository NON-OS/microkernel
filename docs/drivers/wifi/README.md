# Wi-Fi drivers

NONOS has five Wi-Fi [driver capsules](../../overview/glossary-dma-pool.md#driver-capsule): one each for the Realtek RTL8821CE, RTL8822CE and RTL8852BE, one for Intel cards and one for the MediaTek MT7921 and MT7922; this page lists the chips, follows a scan and a join from the Settings panel to the radio, and states what is refused.

## Chips at a glance

Each Wi-Fi driver is a [capsule](../../overview/glossary-boot-root-record.md#capsule): a signed ring 3 program that reaches its card only through grants from the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker).

| Chip | PCI vendor:device | Capsule | State | Page |
|---|---|---|---|---|
| Realtek RTL8821CE | 10ec:b821, 10ec:c821 | `driver.rtl8821ce0` | Works: see the hardware report below the table | [rtl8821ce.md](rtl8821ce.md) |
| Realtek RTL8822CE | 10ec:c822, 10ec:c82f | `driver.rtl8822ce0` | Partial: host-proven only, never run on the card; 2.4 GHz, no IQK | [rtl8822ce.md](rtl8822ce.md) |
| Intel AX211, and AX201 modules on the same platforms | 8086:51f0, 51f1, 54f0, 7a70, 7af0, 7f70 | `driver.iwlwifi0` | Partial: boots, scans and joins against a modelled device only | [iwlwifi.md](iwlwifi.md) |
| Intel BE200 and BE201 (Wi-Fi 7) | 8086:272b, a840, 7740, 4d40 | `driver.iwlwifi0` | Partial: boots, scans and joins against a modelled device only; never booted on the card | [iwlwifi.md](iwlwifi.md) |
| Intel AX210 discrete, Intel Meteor Lake Wi-Fi | 8086:2725, 2729, 7e40 | `driver.iwlwifi0` | Partial: firmware carried ([`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:31-32`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L31-L32 "TyGf")); host-proven only, never booted on the card | [iwlwifi.md](iwlwifi.md) |
| Intel AX200, AX201 on Qu and QuZ platforms | 8086:2723; 02f0, 06f0, 34f0, 3df0, 43f0, 4df0, a0f0 | `driver.iwlwifi0` | Partial: firmware carried ([`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:35-38`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L35-L38 "CcHr")); host-proven only, never booted on the card; a 9560 on the Qu and QuZ ids is not run | [iwlwifi.md](iwlwifi.md) |
| Intel 7260 to 9560, two AX210 family ids without transport values | listed on the iwlwifi page | none | Not run: no firmware boot path in this driver, left unclaimed ([`userland/capsule_driver_iwlwifi/src/pci_match.rs:58`](../../../userland/capsule_driver_iwlwifi/src/pci_match.rs#L58 "runs")) | [iwlwifi.md](iwlwifi.md) |
| Realtek RTL8852BE | 10ec:b852, 10ec:b85b | `driver.rtl8852be0` | Partial: host-proven only, never run on the card; 20 MHz legacy rates, TX power open loop | [rtl8852be.md](rtl8852be.md) |
| MediaTek MT7921, MT7922 (AMD RZ608, RZ616) and MT7920 | 14c3:7961, 7922, 0608, 0616, 7920; 0b48:7922 | `driver.mt7921e0` | Partial: boots, scans and joins WPA2 against a modelled chip only; never booted on a card; firmware from the package of the boot medium | [mt7921](mt7921.md) |
| Other MediaTek, Qualcomm, Broadcom, other Realtek Wi-Fi | listed on the page | none | Not supported | [not-supported.md](not-supported.md) |

Wi-Fi on Realtek RTL8821CE (scan, join, DHCP, DNS, browser traffic). Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

That is the only hardware report for Wi-Fi in this release. Every other statement on these pages comes from the code and from host tests in [proof crates](../../overview/glossary-peer-list.md#proof-crate).

## What no Wi-Fi driver does

- No 6 GHz. The RTL8821CE scans 2.4 GHz channels 1 to 13 only; the iwlwifi path keeps the 2.4 and 5 GHz channels the world-safe domain allows (`userland/capsule_driver_iwlwifi/src/firmware/gen3/nvm/layout.rs`, `NVM_CHANNELS`; `userland/nonos_wifi_core/src/regdom/world.rs`, `world`).
- No country setting. Both drivers keep to one world-safe domain: 2.4 GHz channels 1 to 11 may be probed; 12 and 13, and 5 GHz channels 36 to 64, 100 to 144 and 149 to 165, are listened on and joined only after the network beacon is heard there; 14 is never used.
- No open, TKIP or Enterprise networks. The [security a join accepts](overview/security.md#security-a-join-accepts) is WPA2-Personal or WPA3-Personal with CCMP.
- No access point, mesh or monitor mode, no roaming. Only the iwlwifi path saves power (the Linux balanced scheme); the power save of the RTL8821CE is built but switched off until a hardware run.
- No USB Wi-Fi adapters.

## Parts

- [How a scan and a join travel, and the control protocol](overview/travel.md)
- [The security a join accepts, and what a join answers](overview/security.md)
- [Bring-up stages, saved networks, autojoin](overview/stages.md)
- [Images, firmware and its licence, tests](overview/images.md)

## See also

- [Realtek RTL8821CE](rtl8821ce.md)
- [Realtek RTL8822CE](rtl8822ce.md)
- [Realtek RTL8852BE](rtl8852be.md)
- [Intel iwlwifi](iwlwifi.md)
- [MediaTek MT7921 and MT7922](mt7921.md)
- [Wi-Fi chips with no driver](not-supported.md)
- [Ethernet drivers](../ethernet/README.md)
- [The driver model](../README.md)
- [Wi-Fi and networking for users](../../using/wifi-and-networking.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Manifests and capabilities](../../userland/manifests-and-capabilities.md)
