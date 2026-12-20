# capsule_driver_e1000e

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/e1000e_capsule`)
embeds and spawns it under `nonos-capsule-driver-e1000e` (the
`microkernel-driver-e1000e` build), and net.core and net.l2 reach it through
`src/services/registry/nics.rs`. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_e1000e` is the Intel e1000e Ethernet driver capsule: the
82574 and 82583, and the I217, I218 and I219 PHYs behind the MAC in Intel
PCH chipsets (Linux boards pch_lpt to pch_ptp). It owns the PCI function,
BAR0, the RX/TX DMA rings and raw Ethernet frame movement, and stops at the
frame boundary. The chip list, Linux sources compared and what is verified
are in `docs/drivers/ethernet/intel-e1000e.md`.

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, as driver.e1000_0)
    v
driver.e1000e_0 -- broker MMIO + DMA rings --> 82574 / I217 / I218 / I219
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules and release](docs/release.md)

## Explicit non-goals today

No interrupts, MSI-X, jumbo frames, flow control, EEE, Wake-on-LAN, VLAN,
offloads, RSS, timestamping, or NVM access.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/e1000e_proofs && cargo test`
- Not verified on any hardware or in QEMU yet.
