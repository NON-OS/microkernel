# capsule_driver_igc

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/igc_capsule`)
embeds and spawns it under `nonos-capsule-driver-igc` (the
`microkernel-driver-igc` build), the broker scope row `driver.igc_0` admits
its id list, and net.core and net.l2 reach it through
`src/services/registry/nics.rs`. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_igc` is the Intel I225 and I226 2.5 GbE Ethernet driver
capsule (Linux `igc`). It owns the PCI function, BAR0, one advanced RX
queue, one advanced TX queue and raw Ethernet frame movement, and stops at
the frame boundary. The chip list, Linux sources compared and what is
verified are in `docs/drivers/ethernet/intel-igc.md`.

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, as driver.e1000_0)
    v
driver.igc_0 -- broker MMIO + DMA rings --> I225 / I226 (internal PHY)
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, jumbo frames, flow control, EEE,
Wake-on-LAN, VLAN, offloads, RSS, timestamping, or NVM access. Only the
first port of a multi-port board is taken.
