# capsule_driver_ahci

## Role

`capsule_driver_ahci` is the SATA AHCI controller capsule. Its job is to own
the AHCI PCI function in userland, expose the controller identity and port
state over IPC, and keep SATA command policy out of the kernel.

Soldered eMMC behind an SD Host Controller is not served here: this
capsule carried it until the eMMC code had a capsule of its own, and it is
now `driver.sdhci0` (`userland/capsule_driver_sdhci`), on the block wire.

This slice is a block-controller milestone. It proves discovery, claim, MMIO
mapping, IRQ ownership, AHCI-mode enable, ATA identify, command-list/FIS/PRDT
DMA setup, read/write transfer, flush, and live per-port status telemetry.

```text
signed capsule
    |
    | MkDeviceList / MkDeviceClaim
    v
AHCI PCI function -- MkMmioMap(BAR5 / ABAR) --> user VA
    |
    +-- MkIrqBind / MkIrqPoll / MkIrqAck --> controller events
    `-- MkDmaMap -------------------------> command/FIS/PRDT/data buffers
```

## Parts

- [The microkernel and interface contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [The failure model](docs/failures.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No NCQ, multi-disk serving, partition parsing, filesystem, encryption policy,
or disk cache lives in this capsule.
