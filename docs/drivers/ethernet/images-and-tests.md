# Ethernet drivers: images and tests

Which build carries which Ethernet driver, and what the host tests show on this commit. The drivers themselves are listed on the [Ethernet drivers](README.md) page.

## Which image carries which driver

- The desktop base, which every desktop image builds on, carries virtio-net ([`mk/20-build.mk:1561-1564`](../../../mk/20-build.mk#L1561-L1564 "DESKTOP_BASE_SLUGS"), `DESKTOP_BASE_SLUGS`).
- The full image that `make` builds adds e1000, RTL8139 and RTL8169, with the two Wi-Fi drivers (`Cargo.toml:627-638`, `microkernel-full-gui`).
- The air-gapped [build profile](../../overview/glossary-boot-root-record.md#build-profile) drops every network driver and the whole stack ([`tools/nix/config.nix:50-57`](../../../tools/nix/config.nix#L50-L57 "networkFeatures"), `networkFeatures`).
- `nonos-mk-ethernet-prod` builds the desktop with the e1000, RTL8139 and RTL8169 drivers ([`mk/20-build.mk:1615-1624`](../../../mk/20-build.mk#L1615-L1624 "ETHERNET_DRIVER_ARTIFACTS"), `ETHERNET_DRIVER_ARTIFACTS`). The `nic` lanes of `tools/nonos-qemu-lanes` put another card model in the place of virtio-net ([`tools/nonos-qemu-lanes:23`](../../../tools/nonos-qemu-lanes#L23 "nic")); the e1000, e1000e, igb, RTL8139, PCnet, vmxnet3 and Tulip runs each took a DHCP lease on 27 October 2026 ([evidence](../../release-evidence/0.9.3/drivers/)).
- The build includes the capsule makefile of every wired driver, PCI and USB ([`mk/20-build.mk:795-804`](../../../mk/20-build.mk#L795-L804 "capsule_driver_e1000"), [`mk/20-build.mk:836-840`](../../../mk/20-build.mk#L836-L840 "capsule_driver_cdc_ecm")). Which image carries which is in [Network driver capsules](../driver-capsules-network.md).

## Tests on this commit

Each [proof crate](../../overview/glossary-peer-list.md#proof-crate) compiles the source of its driver with `#[path]` and runs it on the host against models. The flake runs `cargo test --release` with overflow checks on, then clippy with warnings denied ([`tools/nix/checks.nix:112-121`](../../../tools/nix/checks.nix#L112-L121 "testArgs"), `testArgs`, `clippy`). `net_core_proofs` now runs the receive-batch probe of `net.core` against drivers that answer operation 6 with counters, the exchange where [the receive fault](README.md#the-receive-fault) sat; no test runs a driver and `net.core` together.

| Check | Result |
|---|---|
| `proofs-e1000_proofs` | passed, 20 tests |
| `proofs-e1000e_proofs` | passed, 48 tests |
| `proofs-igc_proofs` | passed, 58 tests |
| `proofs-rtl8139_proofs` | passed, 15 tests |
| `proofs-rtl8169_proofs` | failed: the tests pass, then a clippy lint stops the check; see [the RTL8169 family](realtek-rtl8169.md#tests) |
| `proofs-virtio_net_proofs` | passed, 20 tests |
| `usbnet_proofs` | 52 tests pass under `cargo test` on the host |
| `cdc_ecm_proofs` | 24 tests pass under `cargo test` on the host |
| `cdc_ncm_proofs` | 46 tests pass under `cargo test` on the host |
| `rndis_proofs` | 30 tests pass under `cargo test` on the host |
| `net_core_proofs` | 33 tests pass under `cargo test` on the host |

The last five crates changed on this commit; their rows are host `cargo test` runs, and their flake checks have not been run on it.

## See also

- [Ethernet drivers](README.md)
- [How a frame travels](frame-path.md)
- [USB networking](usb-net.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
