# ahci_link_proofs libc_shim

A host stand-in for `nonos_libc`, built under that crate name, for the open paths of the AHCI capsule and of the eMMC path of the SD host capsule ([`Cargo.toml:8`](Cargo.toml#L8 "nonos_libc"), [`src/lib.rs:17`](src/lib.rs#L17 "AHCI")). Users: [`ahci_link_proofs`](../README.md) ([`../Cargo.toml:19`](../Cargo.toml#L19 "libc_shim")) and `emmc_proofs` ([`emmc_proofs/Cargo.toml`](../../emmc_proofs/Cargo.toml#L22 "ahci_link_proofs")).

It exists so a test can hold the driver to an order. Each broker call is logged with the device state the model of the test reads at that instant, and `checks` and `released` read the log: Bus Master on only after a reset has finished and the engines read stopped, the release last, and no DMA grant unmapped by hand before it ([`src/lib.rs:20`](src/lib.rs#L20 "seen")). Register accessors and DMA barriers are the real libc files, mounted by path ([`src/lib.rs:39`](src/lib.rs#L39 "dma_order")).

| File | Holds |
|---|---|
| [`src/log.rs`](src/log.rs), [`src/calls.rs`](src/calls.rs) | the call log and its entries |
| [`src/checks.rs`](src/checks.rs), [`src/released.rs`](src/released.rs) | the orders a bring-up and a release are held to |
| [`src/device.rs`](src/device.rs), [`src/config.rs`](src/config.rs), [`src/pci_bits.rs`](src/pci_bits.rs) | claim, release, PCI config space as a test sets it |
| [`src/dma.rs`](src/dma.rs), [`src/dma_back.rs`](src/dma_back.rs) | page-aligned zeroed grants in host memory, and their return |
| [`src/grants.rs`](src/grants.rs) | register window and interrupt grants |
| [`src/refuse.rs`](src/refuse.rs) | calls a test has the broker refuse |
| [`src/clock.rs`](src/clock.rs), [`src/console.rs`](src/console.rs) | uptime on the model clock, the serial console |
| [`src/types.rs`](src/types.rs), [`src/safe_forms.rs`](src/safe_forms.rs) | broker records as libc lays them out, and the safe wrappers |

## Limits

No interrupt is ever raised, and a grant is plain host memory ([`src/lib.rs:25`](src/lib.rs#L25 "interrupt")). It enforces no capability; a call fails only when a test asks it to.
