# capsule_driver_igb

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/igb_capsule`)
embeds and spawns it under `nonos-capsule-driver-igb` (the
`microkernel-driver-igb` build), and net.core and net.l2 reach it through
`src/services/registry/nics.rs`. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_igb` is the Intel 82575, 82576, 82580, I350, I210 and I211
GbE Ethernet driver capsule, for a copper port. It owns the PCI
function, BAR0, one advanced RX queue, one advanced TX queue and raw
Ethernet frame movement, and stops at the frame boundary. QEMU `igb`
device is an 82576 and drives this path.

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, as driver.e1000_0)
    v
driver.igb_0 -- broker MMIO + DMA rings --> 82575 .. I211 (internal PHY)
    |
    `-- polled: no interrupt is bound
```

## Parts

- [Contracts, authority, runtime, wire, state, rules and release](docs/contracts.md)

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, VMDq or SR-IOV, jumbo frames, flow
control, EEE, Wake-on-LAN, VLAN, offloads, RSS, timestamping, or NVM
access. No fiber, SerDes, SGMII or backplane port. Only the first igb
function in the device list is taken.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/igb_proofs && cargo test`
- Not verified on any hardware or under QEMU yet.
