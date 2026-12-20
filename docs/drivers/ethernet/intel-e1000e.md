# Intel e1000e (82574, 82583, I217, I218, I219)

Since 27 October 2026 the Standard image carries it ([`Cargo.toml:1283`](../../../Cargo.toml#L1283 "nonos-capsule-driver-e1000e")), started only when the PCI inventory finds one of its ids, and the Air-Gapped image drops it ([`tools/nix/config.nix:55`](../../../tools/nix/config.nix#L55 "nonos-capsule-driver-e1000e")). The e1000 driver for the older 8254x family is on the [Intel Ethernet](intel.md) page.

## Device ids

The id table follows the boards Linux binds them to ([`userland/capsule_driver_e1000e/src/constants/ids.rs:51-55`](../../../userland/capsule_driver_e1000e/src/constants/ids.rs#L51-L55 "PCH_PTP"), `PCH_PTP`). Vendor 8086:

| Board | Chips | Device ids |
|---|---|---|
| 82574 | 82574L, 82574LA | 10d3, 10f6 |
| 82583 | 82583V | 150c |
| pch_lpt | I217-LM, I217-V, I218-LM, I218-V and their second and third variants | 153a, 153b, 155a, 1559, 15a0, 15a1, 15a2, 15a3 |
| pch_spt | I219-LM, I219-V, variants 2 to 5 and 12 | 156f, 1570, 15b7, 15b8, 15b9, 15d7, 15d8, 15e3, 15d6, 0d53, 0d55 |
| pch_cnp | I219 variants 6 to 11 | 15bd, 15be, 15bb, 15bc, 15df, 15e0, 15e1, 15e2, 0d4e, 0d4f, 0d4c, 0d4d |
| pch_tgp | I219 variants 13 to 15 | 15fb, 15fc, 15f9, 15fa, 15f4, 15f5 |
| pch_adp | I219 variants 16, 17, 19, 22, 23 | 0dc5, 0dc6, 1a1e, 1a1f, 1a1c, 1a1d, 0dc7, 0dc8, 550c, 550d |
| pch_mtp | I219 variants 18, 20, 21, 24 | 550a, 550b, 550e, 550f, 5510, 5511, 57a0, 57a1 |
| pch_ptp | I219 variants 25, 27, 29 | 57b3, 57b4, 57b7, 57b8, 57b9, 57ba |

Each list maps to a family that selects the bring-up steps for it ([`userland/capsule_driver_e1000e/src/constants/family.rs:37-45`](../../../userland/capsule_driver_e1000e/src/constants/family.rs#L37-L45 "I82574"), `Family::I82574`).

## What the code does

The capsule has the same link protocol and the same polled, interrupt-free design as e1000, with separate receive and transmit rings, and draws its station address the same way (`userland/capsule_driver_e1000e/src/init/station_address.rs:22-26`, `draw`). Its mask is 0xB8018 with Debug optional (`userland/capsule_driver_e1000e/Capsule.mk:26-30`, `CAPSULE_REQUIRED_CAPS`).

Since 27 October 2026 it serves operation 6, `OP_RX_BATCH`, as e1000, igc and virtio-net do: the empty probe is answered with an empty batch, every waiting frame comes in one numbered reply of at most 24 frames and 64 KiB, errored slots are given back and left out, and a batch asked for again by the same number is sent again rather than lost (`userland/capsule_driver_e1000e/src/server/handlers/rx_batch.rs`, `handle`; [`userland/capsule_driver_e1000e/src/queue/rx_batch.rs:37`](../../../userland/capsule_driver_e1000e/src/queue/rx_batch.rs#L37 "take_batch"), `take_batch`). The register snapshot stays at operation 7 (`userland/capsule_driver_e1000e/src/protocol/ops.rs`, `OP_STATS`). `e1000e_proofs` reads its replies with the `batch_served` and `batch_frames` of `net.core`, mounted unmodified ([`userland/e1000e_proofs/src/tests/net_reader.rs`](../../../userland/e1000e_proofs/src/tests/net_reader.rs)).

## How it is wired

In 0.9.2 the build left it out and the kernel could not start it. Since then:

- The build includes its makefile, whose handle is `driver.e1000e_0` ([`mk/20-build.mk:796`](../../../mk/20-build.mk#L796 "capsule_driver_e1000e"), [`userland/capsule_driver_e1000e/Capsule.mk:10`](../../../userland/capsule_driver_e1000e/Capsule.mk#L10 "CAPSULE_HANDLE")).
- The kernel mirror `src/hardware/e1000e_capsule` starts it ([`src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs:26`](../../../src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs#L26 "spawn_e1000e"), `spawn_e1000e`), and the broker scope row gives it the Intel ids it takes ([`src/hardware/broker/scope_table.rs:22`](../../../src/hardware/broker/scope_table.rs#L22 "driver.e1000e_0")).
- `net.core` binds it as a wired card ([`src/services/registry/nics.rs:48`](../../../src/services/registry/nics.rs#L48 "driver.e1000e_0")).

## Tests

`e1000e_proofs` runs the driver files against host memory and a modelled register window. The flake check `proofs-e1000e_proofs` passed with 80 tests on 27 October 2026, and `cargo test` in `userland/e1000e_proofs` passes 82 on 2026-12-14. A 0.9.3 development image under QEMU took a DHCP lease through the e1000e model ([evidence](../../release-evidence/0.9.3/drivers/e1000e/README.md)); no hardware boot exists for it.

## See also

- [Intel Ethernet](intel.md)
- [Ethernet drivers](README.md)
- [The broker API](../broker-api.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
