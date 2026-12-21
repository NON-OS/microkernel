# piix_ide_proofs fuzz

A cargo-fuzz target for the IDENTIFY DEVICE data an ATA disk sends the IDE driver, through the
driver source that [piix_ide_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "piix_ide_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ata_identify`](fuzz_targets/ata_identify.rs#L28 "fuzz_target!(") | Nothing panics; a disk [`parse`](../../capsule_driver_piix_ide/src/disk/identity.rs#L66 "pub fn parse") takes does DMA and LBA, has a capacity neither zero nor past what its addressing reaches ([`ata_identify.rs:35`](fuzz_targets/ata_identify.rs#L35 "addressing reaches")), and is flushed with FLUSH CACHE EXT only when it takes LBA48 ([`ata_identify.rs:37`](fuzz_targets/ata_identify.rs#L37 "only for an LBA48")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The channel registers, the bus master DMA and the request wire are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/piix_ide_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ata_identify -- -max_total_time=1800
```
