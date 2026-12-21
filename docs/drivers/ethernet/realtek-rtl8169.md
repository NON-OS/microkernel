# Realtek RTL8169 family, with the RTL8125

One Realtek PCI Ethernet driver [capsule](../../overview/glossary-boot-root-record.md#capsule), in the image, covers the RTL8169, RTL8168, RTL8111, RTL810x and the 2.5 GbE RTL8125. The RTL8139 driver is on the [Realtek Ethernet](realtek.md) page.

## Identity

The driver takes vendor 0x10EC, PCI class network, subclass Ethernet, with a device id in `RTL8169_DEVICE_IDS` ([`userland/capsule_driver_rtl8169/src/discover/support.rs:19-28`](../../../userland/capsule_driver_rtl8169/src/discover/support.rs#L19-L28 "RTL8169_DEVICE_IDS"), `is_supported`). The ids and what the Linux r8169 driver names them ([`userland/capsule_driver_rtl8169/src/constants/pci.rs:33-34`](../../../userland/capsule_driver_rtl8169/src/constants/pci.rs#L33-L34 "RTL8169_DEVICE_IDS"), `RTL8169_DEVICE_IDS`):

| Device id | Chip |
|---|---|
| 8169, 8167 | PCI RTL8169 and RTL8110 |
| 8168, 8161, 8162 | RTL8168 and RTL8111 |
| 2502, 2600 | parts built on the RTL8168 |
| 8136 | RTL810x, 10/100 only |
| 8125 | RTL8125, 2.5 GbE |
| 3000 | a part built on the RTL8125 |

Left out on purpose: 8126 (RTL8126A, 5 GbE) and 8127 (RTL8127A, 10 GbE), whose start differs from that of the RTL8125; 8129, which the Linux 8139too also claims; and 5000 and 0e10, whose parts Linux does not name.

## Identifying the chip

The PCI id does not settle the chip. Before writing anything, `identify` reads the XID from TxConfig and looks it up in a copy of the Linux chip table ([`userland/capsule_driver_rtl8169/src/chip/detect.rs:36-55`](../../../userland/capsule_driver_rtl8169/src/chip/detect.rs#L36-L55 "identify"), `identify`). Then:

- A chip of version 70 or later, the RTL8126A and RTL8127A families, is refused ([`userland/capsule_driver_rtl8169/src/chip/detect.rs:59-63`](../../../userland/capsule_driver_rtl8169/src/chip/detect.rs#L59-L63 "Unsupported"), `ChipError::Unsupported`).
- An RTL8125 whose register window is too small for its queue register is refused ([`userland/capsule_driver_rtl8169/src/chip/detect.rs:65-67`](../../../userland/capsule_driver_rtl8169/src/chip/detect.rs#L65-L67 "BarTooSmall"), `BarTooSmall`).
- The start sequence follows the family: RTL8169, RTL8125, or RTL8168 with the extra RTL8168G steps ([`userland/capsule_driver_rtl8169/src/hw/start.rs:40-58`](../../../userland/capsule_driver_rtl8169/src/hw/start.rs#L40-L58 "start_8125"), `start_8125`).
- The RTL8125 moved its interrupt and transmit-poll registers; the driver uses the moved ones ([`userland/capsule_driver_rtl8169/src/regmap/layout.rs:24-29`](../../../userland/capsule_driver_rtl8169/src/regmap/layout.rs#L24-L29 "REG_TX_POLL_8125"), `REG_TX_POLL_8125`).

## Authority

The mask is 0xB8018: IPC, Memory, Driver, DeviceEnum, Mmio and Dma, with Debug listed as optional ([`userland/capsule_driver_rtl8169/Capsule.mk:24-27`](../../../userland/capsule_driver_rtl8169/Capsule.mk#L24-L27 "CAPSULE_OPTIONAL_CAPS"), `CAPSULE_OPTIONAL_CAPS`). The spawn request of the kernel holds Debug only in a kernel built with `capsule-serial-debug` ([`src/hardware/rtl8169_capsule/spawn.rs:55-63`](../../../src/hardware/rtl8169_capsule/spawn.rs#L55-L63 "requested_caps"), [`src/capabilities/serial_debug.rs:41-50`](../../../src/capabilities/serial_debug.rs#L41-L50 "serial_debug_cap")). The standard, server, hardened and airgapped profiles drop that feature and the qemu and dev profiles keep it ([`tools/nix/config.nix:116-156`](../../../tools/nix/config.nix#L116-L156 "debugFeatures")), so only qemu and dev images log the `rtl8169:` lines of the driver. The service is `driver.rtl8169_0` on port 4214 ([`userland/capsule_driver_rtl8169/Capsule.mk:13`](../../../userland/capsule_driver_rtl8169/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`).

## How it runs

- Memory-mapped registers only, no port I/O.
- It polls and binds no interrupt.
- It draws a station address every boot and writes it into the IDR registers; the factory address is not a fallback ([`userland/capsule_driver_rtl8169/src/init/mac.rs:39-49`](../../../userland/capsule_driver_rtl8169/src/init/mac.rs#L39-L49 "program"), `program`).
- Operation 6 serves receive batches, and the register snapshot is at operation 7 ([`userland/capsule_driver_rtl8169/src/protocol/ops.rs:23-26`](../../../userland/capsule_driver_rtl8169/src/protocol/ops.rs#L23-L26 "OP_RX_BATCH"), `OP_RX_BATCH`, `OP_STATS`). The snapshot answered at 6, read as a batch, was the cause of [the receive fault](README.md#the-receive-fault).

The kernel starts it on every boot of the full image. The make target `nonos-mk-ethernet-prod` carries it to show that a driver whose chip is absent exits and lets the boot go on; the build comment gives the reason as QEMU having no model of this chip ([`mk/20-build.mk:1615-1619`](../../../mk/20-build.mk#L1615-L1619 "ETHERNET_DRIVER_ARTIFACTS"), `ETHERNET_DRIVER_ARTIFACTS`).

## Tests

`rtl8169_proofs` compiles the driver source and runs it against a modelled part: the station address with the entropy source off, the rings, chip identification from the XID, the RTL8168 and RTL8125 register maps, the per-family start, and link speed decode up to 2500 Mb/s.

On this commit the flake check `proofs-rtl8169_proofs` fails. Its tests pass (72 with the receive batch tests); then clippy, which the check runs with warnings denied, stops on `manual_div_ceil` in the log formatter of the driver ([`userland/capsule_driver_rtl8169/src/log/line.rs:41-43`](../../../userland/capsule_driver_rtl8169/src/log/line.rs#L41-L43 "digits"), `digits`). The lint asks for `div_ceil` in place of an expression that computes the same value.

```sh
cd userland/rtl8169_proofs && cargo test --release --config profile.release.overflow-checks=true
```

Not tested in this release.

## See also

- [Realtek Ethernet](realtek.md)
- [Ethernet drivers](README.md)
- [Intel Ethernet](intel.md)
- [The broker API](../broker-api.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
