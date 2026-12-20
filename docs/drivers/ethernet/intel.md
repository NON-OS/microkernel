# Intel Ethernet

NONOS has three Intel Ethernet driver [capsules](../../overview/glossary-boot-root-record.md#capsule): e1000 for the 8254x family, e1000e (82574, 82583, I217, I218, I219) and igc (I225, I226). The Standard image carries all three, and the Air-Gapped image none. This page covers e1000; [e1000e](intel-e1000e.md) and [igc](intel-igc.md) have their own pages.

## Which driver takes which chip

| Driver | Chips | In the Standard image | State |
|---|---|---|---|
| `driver.e1000_0` | 8254x family, 28 device ids | yes | Works on QEMU: a DHCP lease read in batches ([evidence](../../release-evidence/0.9.3/drivers/e1000/README.md)); no hardware report |
| `driver.e1000e_0` | 82574, 82583, and the I217, I218, I219 PHYs on Intel PCH chipsets, 64 device ids | yes | Works on QEMU: a DHCP lease ([evidence](../../release-evidence/0.9.3/drivers/e1000e/README.md)); no hardware report |
| `driver.igc_0` | I225, I226 and their variants, 16 device ids | yes | Partial: host tests pass; QEMU has no model of the part; no hardware report |

In 0.9.2 an Intel I217, I218, I219, I225 or I226 port had no driver, and the e1000 driver carried [the receive fault](README.md#the-receive-fault): `net.core` dropped every frame it received, so a cable on an 8254x port got no DHCP lease. The fault was fixed and booted on QEMU on 27 October 2026; no wired card has a report from real hardware. Read [what to use instead](../wifi/not-supported.md#what-to-use-instead) before you plan on a wired link.

## e1000 (8254x)

### Device ids

The driver takes an Intel PCI function of class network, subclass Ethernet, whose device id is in `E1000_DEVICE_IDS` and whose BAR0 is a memory BAR ([`userland/capsule_driver_e1000/src/constants/pci.rs:19-23`](../../../userland/capsule_driver_e1000/src/constants/pci.rs#L19-L23 "E1000_DEVICE_IDS"), `E1000_DEVICE_IDS`; [`userland/capsule_driver_e1000/src/discover.rs:63-66`](../../../userland/capsule_driver_e1000/src/discover.rs#L63-L66 "E1000_DEVICE_IDS"), `is_match`). The ids, vendor 8086:

100e, 100f, 1010, 1011, 1012, 1013, 1014, 1015, 1016, 1017, 1018, 1019, 101a, 101d, 101e, 1026, 1027, 1028, 1075, 1076, 1077, 1078, 1079, 107a, 107b, 107c, 1099, 10b5.

### How it runs

- The service is `driver.e1000_0` on port 4210 ([`userland/capsule_driver_e1000/Capsule.mk:17`](../../../userland/capsule_driver_e1000/Capsule.mk#L17 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`).
- The [capability](../../overview/glossary-boot-root-record.md#capability-word) mask is 0xB8018: IPC, Memory, Driver, DeviceEnum, Mmio and Dma, with no optional Debug ([`userland/capsule_driver_e1000/Capsule.mk:24`](../../../userland/capsule_driver_e1000/Capsule.mk#L24 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). The spawn request of the kernel is the same set ([`src/hardware/e1000_capsule/spawn.rs:56-64`](../../../src/hardware/e1000_capsule/spawn.rs#L56-L64 "requested_caps"), `requested_caps`), so the log lines of the driver are dropped in every build.
- It binds no interrupt line and never sets IMS ([`userland/capsule_driver_e1000/src/constants/regs.rs:28-31`](../../../userland/capsule_driver_e1000/src/constants/regs.rs#L28-L31 "REG_IMC"), `IMS`); the reset masks every cause ([`userland/capsule_driver_e1000/src/constants/regs.rs:28`](../../../userland/capsule_driver_e1000/src/constants/regs.rs#L28 "REG_IMC"), `REG_IMC`).
- It draws a new station address every boot and never uses the EEPROM address; without randomness it does not come up ([`userland/capsule_driver_e1000/src/constants/regs.rs:28-37`](../../../userland/capsule_driver_e1000/src/constants/regs.rs#L28-L37 "REG_IMC"), `draw`).
- It answers health check (1), link status (2), MAC address (3), transmit (4), receive (5), receive batch (6) and a register snapshot (7) ([`userland/capsule_driver_e1000/src/protocol/ops.rs:29-32`](../../../userland/capsule_driver_e1000/src/protocol/ops.rs#L29-L32 "OP_RX_BATCH"), `OP_RX_BATCH`, `OP_STATS`). The snapshot sat at 6 in 0.9.2, which was the cause of [the receive fault](README.md#the-receive-fault).

The kernel starts it on every boot of the full image; on a machine without one of these chips it exits with code 2 and claims nothing. See the [Ethernet overview](README.md#behaviour-every-pci-driver-shares).

### Tests

`e1000_proofs` drives the real receive and transmit rings with hostile descriptor values and checks that no copy leaves its slot, and runs the reset and bring-up steps against a modelled part. The flake check `proofs-e1000_proofs` passed with 20 tests on this commit. Kani harnesses sit in `userland/e1000_proofs/src/kani_proofs.rs`; the flake check does not run them.

The make target `nonos-mk-ethernet-prod` builds the desktop with this driver, but no QEMU run target attaches an e1000 device, so this release has no QEMU run for it.

## To run the proofs

The flake runs each [proof crate](../../overview/glossary-peer-list.md#proof-crate) with overflow checks on. The same run by hand:

```sh
cd userland/e1000_proofs && cargo test --release --config profile.release.overflow-checks=true
```

Not tested in this release.

## See also

- [Ethernet drivers](README.md)
- [e1000e](intel-e1000e.md)
- [igc](intel-igc.md)
- [Realtek Ethernet](realtek.md)
- [USB networking](usb-net.md)
- [The broker API](../broker-api.md)
- [Writing a driver](../writing-a-driver.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
