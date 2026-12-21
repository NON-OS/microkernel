# i2c_pci_proofs fuzz

A cargo-fuzz target for which I2C devices a client of the bus driver may reach, through the driver
source that [i2c_pci_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "i2c_pci_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`i2c_reach`](fuzz_targets/i2c_reach.rs#L33 "fuzz_target!(") | Nothing panics; from any declared addresses and any run of writes and reads, the reach never holds address 0 or one wider than seven bits, [`after_read`](../../capsule_driver_i2c_pci/src/transaction/types/narrow.rs#L34 "pub fn after_read") only ever keeps or narrows what it allows ([`i2c_reach.rs:45`](fuzz_targets/i2c_reach.rs#L45 "the reach never widens")) and narrows to the one address that answered ([`i2c_reach.rs:47`](fuzz_targets/i2c_reach.rs#L47 "narrows to the one address")), and a request's body is the length its header names. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The controller's registers and the transfer engine are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/i2c_pci_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run i2c_reach -- -max_total_time=1800
```
