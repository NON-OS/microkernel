# nonos_toolchain_bundle fuzz

cargo-fuzz target for the `nonos-tc/1` bundle parser of [nonos_toolchain_bundle](../README.md) ([`Cargo.toml:21`](Cargo.toml#L21 "nonos_toolchain_bundle")). Each input is a whole bundle file, body and chunk hashes.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`bundle`](fuzz_targets/bundle.rs#L16 "Record::of") | Any bytes, as a bundle file: the parser never panics; a file it admits has a table that is sorted, finds each of its paths, and names only bytes inside the body, no two files over one byte, and every chunk passes against the hashes the root covers. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/nonos_toolchain_bundle/fuzz
cargo +nightly-2026-01-16 fuzz run bundle
```
