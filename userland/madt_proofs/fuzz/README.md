# madt_proofs fuzz

cargo-fuzz target for the MADT parser of the kernel, through the check of [madt_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "madt_proofs")). Each input is copied into a buffer and handed to the shipped parser as the MADT.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`madt`](fuzz_targets/madt.rs#L27 "madt") | Any bytes as an MADT: the parser never panics, records each processor once, and every record stays within what its structure can say. | nightly ([list](../../../fuzz/targets.json#L89 "madt")) |

## Limits

- The declared length is cut to the bytes of the input, as the check does; see the crate page.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/madt_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run madt
```
