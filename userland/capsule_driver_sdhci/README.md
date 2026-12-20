# capsule_driver_sdhci

## Role

`capsule_driver_sdhci` is the SD Host Controller capsule. Its job is to own
the SDHCI PCI function in userland, bring up the soldered eMMC behind it,
and serve that part as a disk on the block wire, `driver.sdhci0`. On a
machine with no eMMC host, it serves a card reader removable slot
instead: an SD memory card, or an MMC card, while one is in it.

On Atom, Celeron and Pentium Silver laptops the only disk is often eMMC
behind an SD Host Controller: the Intel eMMC hosts from Bay Trail to Jasper
Lake and Elkhart Lake, and any SDHCI slot whose capabilities call it
embedded. The eMMC engine is the self-contained `src/emmc/` tree, moved
unchanged from the AHCI capsule, which served it until it had a capsule of
its own: SDHCI 3.0/4.x host with ADMA2, JEDEC eMMC 5.1 card, High Speed at up
to 52 MHz on the widest bus that reads back intact, CMD23 multi-block
transfers, cache flush.

```text
signed capsule
    |
    | MkDeviceList / MkDeviceClaim
    v
SDHCI PCI function -- MkMmioMap(slot BAR) --> user VA
    |
    +-- MkPciConfigWrite --> memory decode, bus master, INTx off
    `-- MkDmaMap --------> ADMA2 descriptor page, 32 KiB data buffer
                               |
kernel block layer <-- block wire (driver.sdhci0) --'
```

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

No SD or SDIO cards, no HS200, HS400 or DDR52, no interrupts, no ACPI-only
hosts, no partition parsing.

## Verification

- Build: `make -B nonos-mk-driver-sdhci`
- Proofs: `cd userland/emmc_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
