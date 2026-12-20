# Realtek Ethernet

NONOS has two Realtek PCI Ethernet driver [capsules](../../overview/glossary-boot-root-record.md#capsule) in the image: one for the RTL8139 and one for the RTL8169 family, which covers the RTL8168, RTL8111, RTL810x and the 2.5 GbE RTL8125. This page covers the RTL8139; [the RTL8169 family](realtek-rtl8169.md) has its own.

## Which driver takes which chip

| Driver | Chips | PCI ids, vendor 10ec | State |
|---|---|---|---|
| `driver.rtl8139_0` | RTL8139 | 8139 | Partial: in the image, host tests pass, receive batches fixed in code but not booted ([the receive fault](README.md#the-receive-fault)), no hardware report, no QEMU run target |
| `driver.rtl8169_0` | RTL8169, RTL8110, RTL8168, RTL8111, RTL810x, RTL8125 | 8169, 8167, 8168, 8161, 8162, 2502, 2600, 8136, 8125, 3000 | Partial: in the image, host tests pass, receive batches fixed in code but not booted ([the receive fault](README.md#the-receive-fault)), no hardware report; its flake check fails on a lint |
| none | RTL8126A, RTL8127A | 8126, 8127 | Not supported: left out of the id table |

In 0.9.2 `net.core` dropped every frame either driver received, so a cable on these ports got no DHCP lease; see [the receive fault](README.md#the-receive-fault). The RTL8139 driver took a DHCP lease on QEMU on 27 October 2026 once it was fixed ([evidence](../../release-evidence/0.9.3/drivers/rtl8139/README.md)); QEMU has no RTL8169 model, so that driver is held by host tests alone.

The USB Realtek RTL8153 and RTL8153B have their own capsule, `capsule_driver_rtl8153`, which drives them in their vendor configuration; an adapter that also offers CDC-ECM may instead be bound there by the CDC-ECM capsule. See [USB networking](usb-net.md).

## RTL8139

### Identity and authority

The driver takes vendor 0x10EC, device 0x8139, PCI class network, subclass Ethernet ([`userland/capsule_driver_rtl8139/src/discover/support.rs:24-30`](../../../userland/capsule_driver_rtl8139/src/discover/support.rs#L24-L30 "is_supported"), `is_supported`; [`userland/capsule_driver_rtl8139/src/constants/pci.rs:18`](../../../userland/capsule_driver_rtl8139/src/constants/pci.rs#L18 "RTL8139_DEVICE_ID"), `RTL8139_DEVICE_ID`). It is the one wired driver that uses port I/O alone: its [capability](../../overview/glossary-boot-root-record.md#capability-word) mask 0x198018 holds IPC, Memory, Driver, DeviceEnum, Dma and Pio, and no Mmio ([`userland/capsule_driver_rtl8139/Capsule.mk:19`](../../../userland/capsule_driver_rtl8139/Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). The kernel requests the same set and no Debug ([`src/hardware/rtl8139_capsule/spawn.rs:55-63`](../../../src/hardware/rtl8139_capsule/spawn.rs#L55-L63 "requested_caps"), `requested_caps`), so its own log lines are dropped. The service is `driver.rtl8139_0` on port 4212 ([`userland/capsule_driver_rtl8139/Capsule.mk:13`](../../../userland/capsule_driver_rtl8139/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`).

### How it runs

- Every register access goes through port I/O granted by the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker); packet buffers come from DMA grants.
- It polls and binds no interrupt.
- It draws a station address every boot and writes it into the IDR registers; the factory address is not a fallback ([`userland/capsule_driver_rtl8139/src/init/mac.rs:42-53`](../../../userland/capsule_driver_rtl8139/src/init/mac.rs#L42-L53 "program"), `program`).
- Operation 6 serves receive batches and operation 7 the register snapshot ([`userland/capsule_driver_rtl8139/src/protocol/ops.rs:23-26`](../../../userland/capsule_driver_rtl8139/src/protocol/ops.rs#L23-L26 "OP_RX_BATCH"), `OP_RX_BATCH`, `OP_STATS`); the snapshot sat at 6 in 0.9.2, see [the receive fault](README.md#the-receive-fault).

### Tests

`rtl8139_proofs` checks the receive ring walk: every read lands at the wrapped offset and a frame copy never leaves the buffer of the caller, whatever length the device writes. Kani harnesses for it sit in `userland/rtl8139_proofs/src/kani_proofs/`; the flake check does not run them. The flake check `proofs-rtl8139_proofs` passed with 15 tests on 0.9.2; with the receive batch tests it runs 20.

## See also

- [Ethernet drivers](README.md)
- [The RTL8169 family](realtek-rtl8169.md)
- [Intel Ethernet](intel.md)
- [USB networking](usb-net.md)
- [Wi-Fi drivers](../wifi/README.md)
- [The broker API](../broker-api.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
