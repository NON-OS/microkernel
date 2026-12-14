# Driver capsules: network

The 23 network driver capsules in the tree: wired Ethernet on PCI and in virtual machines, USB Ethernet, Wi-Fi, and the Bluetooth host. Each one serves a card that the kernel holds to the network stack, so no app can send to a card directly ([`src/services/registry/held_cards.rs:23`](../../src/services/registry/held_cards.rs#L23 "card_callers")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_e1000` | Ethernet: Intel 8254x | [`nonos-capsule-driver-e1000`](../../Cargo.toml#L303 "nonos-capsule-driver-e1000") | [yes](../../Cargo.toml#L1294 "nonos-capsule-driver-e1000") | [README](../../userland/capsule_driver_e1000/README.md) |
| `capsule_driver_e1000e` | Ethernet: Intel 82574, 82583, I217 to I219 | [`nonos-capsule-driver-e1000e`](../../Cargo.toml#L306 "nonos-capsule-driver-e1000e") | [yes](../../Cargo.toml#L1279 "nonos-capsule-driver-e1000e") | [README](../../userland/capsule_driver_e1000e/README.md) |
| `capsule_driver_igb` | Ethernet: Intel 82575 to I350, I210, I211 | [`nonos-capsule-driver-igb`](../../Cargo.toml#L304 "nonos-capsule-driver-igb") | [yes](../../Cargo.toml#L1278 "nonos-capsule-driver-igb") | [README](../../userland/capsule_driver_igb/README.md) |
| `capsule_driver_igc` | Ethernet: Intel I225, I226 2.5 GbE | [`nonos-capsule-driver-igc`](../../Cargo.toml#L307 "nonos-capsule-driver-igc") | [yes](../../Cargo.toml#L1280 "nonos-capsule-driver-igc") | [README](../../userland/capsule_driver_igc/README.md) |
| `capsule_driver_ixgbe` | Ethernet: Intel 82599, X540, X550 10 GbE | [`nonos-capsule-driver-ixgbe`](../../Cargo.toml#L305 "nonos-capsule-driver-ixgbe") | [yes](../../Cargo.toml#L1281 "nonos-capsule-driver-ixgbe") | [README](../../userland/capsule_driver_ixgbe/README.md) |
| `capsule_driver_rtl8139` | Ethernet: Realtek RTL8139 | [`nonos-capsule-driver-rtl8139`](../../Cargo.toml#L316 "nonos-capsule-driver-rtl8139") | [yes](../../Cargo.toml#L1295 "nonos-capsule-driver-rtl8139") | [README](../../userland/capsule_driver_rtl8139/README.md) |
| `capsule_driver_rtl8169` | Ethernet: Realtek RTL8169, RTL8168 family | [`nonos-capsule-driver-rtl8169`](../../Cargo.toml#L317 "nonos-capsule-driver-rtl8169") | [yes](../../Cargo.toml#L1296 "nonos-capsule-driver-rtl8169") | [README](../../userland/capsule_driver_rtl8169/README.md) |
| `capsule_driver_pcnet` | Ethernet: AMD PCnet, virtual machines | [`nonos-capsule-driver-pcnet`](../../Cargo.toml#L318 "nonos-capsule-driver-pcnet") | [yes](../../Cargo.toml#L1297 "nonos-capsule-driver-pcnet") | [README](../../userland/capsule_driver_pcnet/README.md) |
| `capsule_driver_tulip` | Ethernet: DEC 21140, 21143, virtual machines | [`nonos-capsule-driver-tulip`](../../Cargo.toml#L320 "nonos-capsule-driver-tulip") | [yes](../../Cargo.toml#L1299 "nonos-capsule-driver-tulip") | [README](../../userland/capsule_driver_tulip/README.md) |
| `capsule_driver_vmxnet3` | Ethernet: VMware paravirtual | [`nonos-capsule-driver-vmxnet3`](../../Cargo.toml#L319 "nonos-capsule-driver-vmxnet3") | [yes](../../Cargo.toml#L1298 "nonos-capsule-driver-vmxnet3") | [README](../../userland/capsule_driver_vmxnet3/README.md) |
| `capsule_driver_virtio_net` | Ethernet: virtio | [`nonos-capsule-driver-virtio-net`](../../Cargo.toml#L297 "nonos-capsule-driver-virtio-net") | [yes, from `microkernel-desktop-base`](../../Cargo.toml#L1226 "nonos-capsule-driver-virtio-net") | [README](../../userland/capsule_driver_virtio_net/README.md) |
| `capsule_driver_netvsc` | Ethernet: Hyper-V synthetic | [`nonos-capsule-driver-netvsc`](../../Cargo.toml#L355 "nonos-capsule-driver-netvsc") | no | [README](../../userland/capsule_driver_netvsc/README.md) |
| `capsule_driver_cdc_ecm` | USB Ethernet: CDC ECM | [`nonos-capsule-driver-cdc-ecm`](../../Cargo.toml#L336 "nonos-capsule-driver-cdc-ecm") | [yes](../../Cargo.toml#L1282 "nonos-capsule-driver-cdc-ecm") | [README](../../userland/capsule_driver_cdc_ecm/README.md) |
| `capsule_driver_cdc_ncm` | USB Ethernet: CDC NCM | [`nonos-capsule-driver-cdc-ncm`](../../Cargo.toml#L337 "nonos-capsule-driver-cdc-ncm") | [yes](../../Cargo.toml#L1283 "nonos-capsule-driver-cdc-ncm") | [README](../../userland/capsule_driver_cdc_ncm/README.md) |
| `capsule_driver_rndis` | USB Ethernet: RNDIS | [`nonos-capsule-driver-rndis`](../../Cargo.toml#L338 "nonos-capsule-driver-rndis") | [yes](../../Cargo.toml#L1284 "nonos-capsule-driver-rndis") | [README](../../userland/capsule_driver_rndis/README.md) |
| `capsule_driver_ax88179` | USB Ethernet: ASIX AX88179, AX88178A | [`nonos-capsule-driver-ax88179`](../../Cargo.toml#L339 "nonos-capsule-driver-ax88179") | no | [README](../../userland/capsule_driver_ax88179/README.md) |
| `capsule_driver_rtl8153` | USB Ethernet: Realtek RTL8153, RTL8153B | [`nonos-capsule-driver-rtl8153`](../../Cargo.toml#L340 "nonos-capsule-driver-rtl8153") | no | [README](../../userland/capsule_driver_rtl8153/README.md) |
| `capsule_driver_iwlwifi` | Wi-Fi: Intel | [`nonos-capsule-driver-iwlwifi`](../../Cargo.toml#L311 "nonos-capsule-driver-iwlwifi") | [yes](../../Cargo.toml#L1302 "nonos-capsule-driver-iwlwifi") | [README](../../userland/capsule_driver_iwlwifi/README.md) |
| `capsule_driver_rtl8821ce` | Wi-Fi: Realtek RTL8821CE | [`nonos-capsule-driver-rtl8821ce`](../../Cargo.toml#L312 "nonos-capsule-driver-rtl8821ce") | [yes](../../Cargo.toml#L1303 "nonos-capsule-driver-rtl8821ce") | [README](../../userland/capsule_driver_rtl8821ce/README.md) |
| `capsule_driver_rtl8822ce` | Wi-Fi: Realtek RTL8822CE | [`nonos-capsule-driver-rtl8822ce`](../../Cargo.toml#L313 "nonos-capsule-driver-rtl8822ce") | [yes](../../Cargo.toml#L1304 "nonos-capsule-driver-rtl8822ce") | [README](../../userland/capsule_driver_rtl8822ce/README.md) |
| `capsule_driver_rtl8852be` | Wi-Fi: Realtek RTL8852BE | [`nonos-capsule-driver-rtl8852be`](../../Cargo.toml#L315 "nonos-capsule-driver-rtl8852be") | [yes](../../Cargo.toml#L1306 "nonos-capsule-driver-rtl8852be") | [README](../../userland/capsule_driver_rtl8852be/README.md) |
| `capsule_driver_mt7921` | Wi-Fi: MediaTek MT7921, MT7922, MT7920 | [`nonos-capsule-driver-mt7921`](../../Cargo.toml#L314 "nonos-capsule-driver-mt7921") | [yes](../../Cargo.toml#L1305 "nonos-capsule-driver-mt7921") | [README](../../userland/capsule_driver_mt7921/README.md) |
| `capsule_driver_bt_usb` | Bluetooth LE host on USB | [`nonos-capsule-driver-bt-usb`](../../Cargo.toml#L344 "nonos-capsule-driver-bt-usb") | [yes](../../Cargo.toml#L1285 "nonos-capsule-driver-bt-usb") | [README](../../userland/capsule_driver_bt_usb/README.md) |

Twenty of the 23 are in `microkernel-full-gui`. The other three build only through their own profiles: netvsc ([`Cargo.toml:1025`](../../Cargo.toml#L1025 "microkernel-driver-netvsc")), AX88179 ([`Cargo.toml:863`](../../Cargo.toml#L863 "microkernel-driver-ax88179")) and RTL8153 ([`Cargo.toml:831`](../../Cargo.toml#L831 "microkernel-driver-rtl8153")).

## Who may reach a card

`NICS` names the endpoint of every card driver and what carries its frames, wired or Wi-Fi ([`src/services/registry/nics.rs:45`](../../src/services/registry/nics.rs#L45 "NICS")). `card_callers` looks an endpoint up there, and the link decides the callers: a wired card answers `net.core` and `net.l2` ([`src/services/registry/held_cards.rs:46`](../../src/services/registry/held_cards.rs#L46 "WIRED_STACK")); a Wi-Fi card answers `net.core`, the three Settings windows and the setup wizard ([`src/services/registry/held_cards.rs:51-52`](../../src/services/registry/held_cards.rs#L51-L52 "WIFI_STACK")). The MediaTek card registers as `driver.mt7921e0` ([`src/services/registry/nics.rs:67`](../../src/services/registry/nics.rs#L67 "driver.mt7921e0")). The Bluetooth host is not a card: `HELD` holds `driver.bt_usb0` to Settings and the shell ([`src/services/registry/held_table.rs:31`](../../src/services/registry/held_table.rs#L31 "BLUETOOTH_PANELS")).

The same table takes the cards out of a boot with no network: `refused` turns away any name in `NICS` when the boot mode allows no network ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:37`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L37 "NICS")). An Air-Gapped image goes further and compiles all 22 network driver features out ([`tools/nix/config.nix:50-61`](../../tools/nix/config.nix#L50-L61 "networkFeatures")); Hardened and Air-Gapped also drop the Bluetooth host ([`tools/nix/config.nix:72`](../../tools/nix/config.nix#L72 "radioFeatures")).

## Limits

- A "yes" says the image carries the driver, not that the card passes traffic. [Ethernet drivers](ethernet/README.md) and [Wi-Fi drivers](wifi/README.md) give what each driver does on which chip.

## Check it yourself

```
sed -n '/^microkernel-full-gui = \[/,/^\]/p' Cargo.toml | grep -E 'e1000|igb|igc|ixgbe|rtl81|pcnet|vmxnet3|tulip|cdc-|rndis|iwlwifi|rtl88|mt7921|bt-usb'
grep -n 'Link::' src/services/registry/nics.rs
ls nonos-data/trust/capsules | grep -E 'driver_(e1000e|igc|ax88179|rtl8153)\.manifest'
```
