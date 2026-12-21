# blockfs_decode_proofs fuzz

cargo-fuzz targets for the BlockFS superblock and node decoders, through the checks of [blockfs_decode_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "blockfs_decode_proofs")). Each check decodes the bytes and, when they decode, asks the encoder to write the same record back byte for byte ([`check.rs:32`](../src/check.rs#L32 "assert_eq"), [`check.rs:40`](../src/check.rs#L40 "assert_eq")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`superblock`](fuzz_targets/superblock.rs#L25 "superblock") | Any bytes as a superblock: the decoder never panics, and a superblock it decodes is the one its encoder writes. | nightly ([list](../../../fuzz/targets.json#L101 "superblock")) |
| [`node`](fuzz_targets/node.rs#L25 "node") | Any bytes as a node: the decoder never panics, and a node it decodes is the one its encoder writes. | nightly ([list](../../../fuzz/targets.json#L105 "node")) |

## Limits

- Both records carry a BLAKE3 digest of their bytes, which the fuzzer cannot forge; past the length, magic and version checks it reaches the refusal, and the accepted path is held by the host tests.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/blockfs_decode_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run superblock
cargo +nightly-2026-01-16 fuzz run node
```
