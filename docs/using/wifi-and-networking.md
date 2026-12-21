# Wi-Fi and networking

Put a NONOS machine on a network: join Wi-Fi in Settings, plug in a cable, and read what the status lines and join errors mean.

## Before you start

You need a network card NONOS has a driver for, an image that carries that driver, and a boot that runs the network.

- Wi-Fi: the Realtek RTL8821CE (PCI `10ec:b821` or `10ec:c821`) and Intel cards through the iwlwifi driver, the two that have run on their cards. The panels also ask the Realtek RTL8822CE, MediaTek MT7921 and MT7922, and Realtek RTL8852BE drivers, which have never yet run on their cards ([`services.rs:31-40`](../../userland/nonos_wifi_client/src/driver/services.rs#L31-L40 "MediaTek")). The Intel driver joins only on the parts whose firmware it boots; see [the Intel Wi-Fi page](../drivers/wifi/iwlwifi.md).
- Wired: `virtio_net` for QEMU, and the Intel and Realtek driver capsules. On QEMU each driver with a model there gets a DHCP lease; no wired card has a report from real hardware yet (see [Ethernet](wifi-and-networking/wired.md#ethernet)). Which cards each one takes, by PCI id, is on the [Ethernet](../drivers/ethernet/README.md) pages.
- The standard and hardened images carry all of these drivers ([`profiles.json`](../../tools/nix/profiles.json), [`profiles.json`](../../tools/nix/profiles.json)). The `qemu` image carries only `virtio_net`, so it has no Wi-Fi ([`profiles.json`](../../tools/nix/profiles.json)). An image built with the `airgapped` profile carries no network driver, stack or online program at all ([`config.nix:135`](../../tools/nix/config.nix#L135 "no network driver")).
- The Air-Gapped, Safe Mode and Recovery boot modes start no network driver and no network service ([`profile.rs:19`](../../src/userspace/init/app_choice/profile.rs#L19 "network driver")). See [boot modes](../install/boot-modes.md).

Realtek RTL8821CE Wi-Fi, for scanning, joining, DHCP, DNS and browser traffic: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

Everything else on this page is stated from the code, and the host tests of the Wi-Fi path passed on 2026-12-21 ([Wi-Fi images and tests](../drivers/wifi/overview/images.md#tests-on-2026-12-21)).

## Which networks can be joined

The drivers share one join engine. It runs WPA2-Personal (PSK and PSK-SHA256) and WPA3-Personal (SAE), with CCMP-128, or GCMP-256 where the access point and the radio both offer it ([`ciphers.rs:17`](../../userland/nonos_wifi_core/src/rsn/select/ciphers.rs#L17 "GCMP-256")). It refuses:

- open networks, with no RSN element ([`failure.rs:28`](../../userland/nonos_wifi_core/src/mlme/failure.rs#L28 "open network"));
- TKIP, 802.1X Enterprise, FT and OWE ([`selecterror.rs:23`](../../userland/nonos_wifi_core/src/rsn/select/selecterror.rs#L23 "TKIP"), [`selecterror.rs:25`](../../userland/nonos_wifi_core/src/rsn/select/selecterror.rs#L25 "Enterprise"));
- access points that admit only 802.11n stations ([`failure.rs:36`](../../userland/nonos_wifi_core/src/mlme/failure.rs#L36 "802.11n")).

A network that offers WPA3 and WPA2 side by side is joined with WPA3 ([`joinpolicy.rs:18`](../../userland/nonos_wifi_core/src/rsn/select/joinpolicy.rs#L18 "SAE is taken")). A WPA3 join that does not finish is not tried again with WPA2 ([`run.rs:50-51`](../../userland/capsule_driver_rtl8821ce/src/serve/connect/run.rs#L50-L51 "WPA3 and WPA2")). A network saved as WPA3 is never joined with WPA2 ([`joinpolicy.rs:21`](../../userland/nonos_wifi_core/src/rsn/select/joinpolicy.rs#L21 "saved as WPA3")).

A passphrase is 8 to 63 characters, or 64 hex digits ([`psk.rs:18`](../../userland/nonos_wifi_core/src/wpa/psk.rs#L18 "8 to 63")).

Two notes in the interface are older than this code. The `Connection` card in Settings reads `WPA2-Personal or open. WPA3 (SAE) cannot be joined.` ([`wifi.rs:30`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L30 "WPA2-Personal or open")), and setup offers open networks ([`network_lines.rs:36`](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L36 "Open network")). The drivers' code is what runs: WPA3-Personal joins, open networks do not.

A hidden network cannot be joined in this release. Settings joins only the highlighted network from its scan list, and there is no field to type a network name ([`join.rs:27`](../../userland/capsule_settings/src/settings/state/wifi/join.rs#L27 "highlighted network")). The drivers can probe by name for a network saved as hidden ([`mod.rs:26`](../../userland/nonos_wifi_client/src/join_wire/mod.rs#L26 "hidden")), but nothing in this release saves a network that way ([`store.rs:43`](../../userland/nonos_wifi_client/src/saved/store.rs#L43 "hidden: false")).

## Limits in this release

- No open, TKIP, Enterprise or hidden networks ([`failure.rs:28`](../../userland/nonos_wifi_core/src/mlme/failure.rs#L28 "open network")).
- No wired card has a report from real hardware yet (see [Ethernet](wifi-and-networking/wired.md#ethernet)).
- No USB Wi-Fi driver. The standard image carries the CDC-ECM, CDC-NCM and RNDIS drivers for USB tethering and USB Ethernet ([`profiles.json`](../../tools/nix/profiles.json)), not yet tried on a real device (see [USB tethering](wifi-and-networking/wired.md#usb-tethering-and-usb-ethernet)).
- No Wi-Fi in the `qemu` image ([`config.nix:143`](../../tools/nix/config.nix#L143 "without the drivers")).
- No IPv6.
- No Wi-Fi command in the Terminal.
- Saved networks need a TPM and a boot that keeps data ([`write.rs:39`](../../userland/nonos_wifi_client/src/saved/write.rs#L39 "TPM")).

## Parts

- [Join a Wi-Fi network](wifi-and-networking/join.md)
- [Remember networks, and what the status shows](wifi-and-networking/remember.md)
- [Join errors](wifi-and-networking/errors.md)
- [Ethernet, USB tethering, DHCP and DNS](wifi-and-networking/wired.md)
- [Where this comes from](wifi-and-networking/sources.md)

## See also

- [Wi-Fi drivers](../drivers/wifi/README.md)
- [RTL8821CE](../drivers/wifi/rtl8821ce.md)
- [Ethernet drivers](../drivers/ethernet/README.md)
- [Privacy networks](privacy-network.md)
- [Settings](settings.md)
- [Terminal](terminal.md)
- [Hardware support matrix](../hardware/MATRIX.md)
