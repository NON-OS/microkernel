# Realtek RTL8821CE

The RTL8821CE driver [capsule](../../overview/glossary-boot-root-record.md#capsule) runs the Wi-Fi function of the Realtek RTL8821CE PCIe card on 2.4 GHz: it scans, joins WPA2 and WPA3 networks and carries traffic for `net.core`.

## What works

Wi-Fi on Realtek RTL8821CE (scan, join, DHCP, DNS, browser traffic). Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), maintainer hardware report, 6 October 2026; the image commit was not recorded.

The rest of this page is read from the code and from the host tests in `rtl8821ce_proofs` and `nonos_wifi_core_proofs`. Those cover WPA3-SAE, PSK-SHA256, group rekeys, deauthentication and the hidden-network probe. The hardware report does not say which security its join used.

## Identity

The driver takes one PCI function: vendor 0x10EC, device 0xB821 or 0xC821, the two ids Linux v6.12 rtw88 binds the chip by (`userland/capsule_driver_rtl8821ce/src/constants/pci.rs`, `RTL8821CE_DEVICE_IDS`); the inventory of the kernel and the scope row of the broker name the same two, and `kernel_proofs` holds the inventory to the list of the driver. Only a 0xC821 card has been run on real hardware. Its registers sit in the first memory BAR with a non-zero size, which on this chip is not BAR0, so `find` looks for it ([`userland/capsule_driver_rtl8821ce/src/discover.rs:47-65`](../../../userland/capsule_driver_rtl8821ce/src/discover.rs#L47-L65 "RTL8821CE_DEVICE_IDS")).

The kernel starts the capsule only when the boot PCI scan found 10ec:b821 or 10ec:c821 ([`src/userspace/init/spawn_plan/drivers_wifi.rs:58-70`](../../../src/userspace/init/spawn_plan/drivers_wifi.rs#L58-L70 "spawn_rtl8821ce"), `spawn_rtl8821ce`). Its service is `driver.rtl8821ce0` on port 4234 ([`userland/capsule_driver_rtl8821ce/Capsule.mk:15`](../../../userland/capsule_driver_rtl8821ce/Capsule.mk#L15 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`).

## Authority

The [manifest](../../overview/glossary-linux-personality.md#manifest) asks for the [capability](../../overview/glossary-boot-root-record.md#capability-word) mask 0xB8018: IPC, Memory, Driver, DeviceEnum, Mmio and Dma, with Debug (0x100) optional ([`userland/capsule_driver_rtl8821ce/Capsule.mk:27-30`](../../../userland/capsule_driver_rtl8821ce/Capsule.mk#L27-L30 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`, `CAPSULE_OPTIONAL_CAPS`). The spawn request of the kernel matches it and adds Debug only through `serial_debug_cap` ([`src/hardware/rtl8821ce_capsule/spawn.rs:56-62`](../../../src/hardware/rtl8821ce_capsule/spawn.rs#L56-L62 "serial_debug_cap"), `requested_caps`), which returns Debug only in a build with the `capsule-serial-debug` feature ([`src/capabilities/serial_debug.rs:41-50`](../../../src/capabilities/serial_debug.rs#L41-L50 "serial_debug_cap"), `serial_debug_cap`).

- No Irq: the driver polls its rings and binds no interrupt.
- No Crypto: `CryptoRandom`, which draws the station address, the handshake nonce and the SAE secrets, is open to every capsule.
- No FileSystem and no Network capability. The passphrase arrives with each connect request; the saved list lives in the client, not here.

## Parts

- [Bring-up](rtl8821ce/bring-up.md)
- [Station address, scanning, joining, traffic and firmware](rtl8821ce/running.md)
- [What the driver did, and the tests](rtl8821ce/status.md)

## Not supported

- 5 GHz channels: the scan list has channels 1 to 13 only.
- Open, TKIP and Enterprise networks, and access points that admit only 802.11n stations.
- Access point, mesh and monitor mode, roaming, and stored profiles inside the driver. The driver has no code for them.
- Power save: built and proven on the host, switched off until a run on the hardware; see [running](rtl8821ce/running.md#power-save).
- The Bluetooth half of the card.

## See also

- [Wi-Fi drivers](README.md)
- [Intel iwlwifi](iwlwifi.md)
- [Wi-Fi chips with no driver](not-supported.md)
- [The broker API](../broker-api.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Wi-Fi and networking for users](../../using/wifi-and-networking.md)
