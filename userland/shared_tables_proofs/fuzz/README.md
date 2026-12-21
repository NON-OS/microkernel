# shared_tables_proofs fuzz

cargo-fuzz target for the SPCR and PCCT parsers of the kernel, through the checks of [shared_tables_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "shared_tables_proofs")). Each input goes to both parsers as given, then sealed as each table so that it passes the header check.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`shared_tables`](fuzz_targets/shared_tables.rs#L27 "all(data)") | Any bytes as an SPCR and as a PCCT: neither parser panics or reads a table that fails its header check, every field is the one at its offset, and the subspaces tile the table. | nightly ([list](../../../fuzz/targets.json#L93 "shared_tables")) |

## Limits

- Sealing sets the length to the bytes of the input, so a declared length shorter than the input is reached only by the unsealed pass.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/shared_tables_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run shared_tables
```
