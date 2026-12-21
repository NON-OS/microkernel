# nonos_blk_wire fuzz

A cargo-fuzz target for the block wire format in [nonos_blk_wire](../README.md): the request
header a disk driver reads and the IDENTIFY body it answers with
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_blk_wire")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`blk_wire`](fuzz_targets/blk_wire.rs#L61 "fuzz_target!(") | Nothing panics; a header is taken exactly when it is long enough and carries the magic and version, the driver answers under the header it read, and an IDENTIFY body holds only a model and serial that fit and print, zero padded. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks a check:

- any bytes as a request: [`decode_request`](../src/decode.rs#L19 "pub fn decode_request")
  takes one exactly when it holds a whole header with the block wire magic and version, and the
  response header written from it is the request's own header
  ([`blk_wire.rs:34`](fuzz_targets/blk_wire.rs#L34 "assert_eq!(out, b[..HDR_LEN])")); a body that
  `body_fits` takes is the length the header names;
- any bytes cut into a model and a serial:
  [`encode_identify`](../src/identify.rs#L47 "pub fn encode_identify") gives a body exactly when
  both, trailing spaces trimmed, fit their fields and print
  ([`blk_wire.rs:53`](fuzz_targets/blk_wire.rs#L53 "let Some(out) = encode_identify")), and the
  body holds them as trimmed with zeros after
  ([`blk_wire.rs:58`](fuzz_targets/blk_wire.rs#L58 "assert!(out[4 + m.len()")).

## Limits

- Who a driver serves its medium to (`medium_rule`) and the drivers themselves are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_blk_wire/fuzz
cargo +nightly-2026-01-16 fuzz run blk_wire -- -max_total_time=1800
```
