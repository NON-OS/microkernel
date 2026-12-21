# acpi_table_proofs fuzz

cargo-fuzz target for the ACPI table decoders of the kernel, through the checks of [acpi_table_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "acpi_table_proofs")). Each input is handed to every decoder at once, as if it were each table in turn.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`acpi_tables`](fuzz_targets/acpi_tables.rs#L27 "all") | Any bytes, as an MADT, MCFG, HPET, SLIT, SRAT, LPIT, HMAT, WDAT and FADT: no decoder panics, what each returns stays inside what its table may say, and the FADT decodes the same whatever lies past its declared length. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- One input is every table at once, so a structure that only one decoder reads deeply shares the corpus with the others.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/acpi_table_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run acpi_tables
```
