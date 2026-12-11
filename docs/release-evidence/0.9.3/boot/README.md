# Boots on QEMU (TCG)

- **Run:** the Standard development image (`tools/nonos-dev-image --profile standard`: the drivers of Standard, throwaway keys) of the 0.9.3 tree, booted under QEMU (TCG) with `tools/nonos-drive`, once per network card model.
- **Result:**

| Boot | Lane | Result |
|---|---|---|
| default | virtio-net, xHCI stick, NVMe target, ICH9 AHCI with a QEMU disk | setup wizard up, `[NET-CORE] lease 10.0.2.15/24 gw 10.0.2.2`, `[HW] 11 driven, 0 known and held, 2 need none, 0 unknown`, no fault, no driver exit error |
| e1000e | `nic=e1000e` | `[NET-CORE] lease 10.0.2.15/24 gw 10.0.2.2` |
| igb | `nic=igb` | lease, as above |
| e1000 | `nic=e1000` | lease, as above |
| rtl8139 | `nic=rtl8139` | lease, as above |

- **Wi-Fi drivers without their cards:** `[DRIVER-IWLWIFI]`, `[DRIVER-RTL8821CE]`, `[DRIVER-RTL8822CE]`, `[DRIVER-MT7921]` and `[DRIVER-RTL8852BE]` each print `no controller present, not spawned`. No serial line carries a MAC address.
- **Not covered:** a Wi-Fi card (QEMU has none) and traffic past the gateway, since the run had no outbound network.
