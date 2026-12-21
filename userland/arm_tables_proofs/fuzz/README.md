# arm_tables_proofs fuzz

cargo-fuzz target for the Arm table parsers of the kernel, through the checks of [arm_tables_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "arm_tables_proofs")). Each input goes to every parser as given, then sealed as each table so that it passes the header check.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`arm_tables`](fuzz_targets/arm_tables.rs#L27 "all(data)") | Any bytes as a DBG2, a GTDT, an MADT and a PPTT: no parser panics or reads a table that fails its header check, every structure lies inside the table, and no reference loops. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- Sealing sets the length to the bytes of the input, so a declared length shorter than the input is reached only by the unsealed pass.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/arm_tables_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run arm_tables
```
