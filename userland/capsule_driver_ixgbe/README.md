# capsule_driver_ixgbe

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/ixgbe_capsule`)
embeds and spawns it under `nonos-capsule-driver-ixgbe` (the
`microkernel-driver-ixgbe` build), and net.core and net.l2 reach it through
`src/services/registry/nics.rs`. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_ixgbe` is the Intel 82599 (X520), X540 and X550 10GbE
Ethernet driver capsule. It owns the PCI function, BAR0, one
advanced RX queue, one advanced TX queue and raw Ethernet frame movement,
and stops at the frame boundary. QEMU has no ixgbe device: this driver runs
on hardware only.

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, as driver.e1000_0)
    v
driver.ixgbe_0 -- broker MMIO + DMA rings --> 82599 / X540 / X550
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, DCB, VMDq or SR-IOV, jumbo frames,
flow control, offloads, RSS, timestamping, EEPROM or PHY access. No SFP+
module identification or setup: an 82599 SFP+ port runs in the mode firmware
left in AUTOC, which a DA cable usually needs nothing more for and an optical
module may. No 82598 and no X550EM (firmware- or external-PHY-managed
links). Only the first ixgbe function in the device list is taken.
