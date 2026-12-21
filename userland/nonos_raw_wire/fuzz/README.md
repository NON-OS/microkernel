# nonos_raw_wire fuzz

A cargo-fuzz target for the raw network service wire format in [nonos_raw_wire](../README.md):
the requests a client sends net.raw and the replies it reads back
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_raw_wire")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`raw_wire`](fuzz_targets/raw_wire.rs#L64 "fuzz_target!(") | Nothing panics; any request or reply a reader takes, its writer makes again byte for byte, and any request or reply a writer makes reads back as what it was given. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks a direction:

- any bytes as a request: one [`parse`](../src/read.rs#L38 "pub fn parse") takes is written
  again by `request` to the same bytes
  ([`raw_wire.rs:30`](fuzz_targets/raw_wire.rs#L30 "assert_eq!(&out[..n], b)")), and any bytes
  as a reply to the op and request id in their own header: one
  [`answer`](../src/read.rs#L48 "pub fn answer") takes is written again by `reply` to the same
  bytes ([`raw_wire.rs:38`](fuzz_targets/raw_wire.rs#L38 "assert_eq!(out, b)"));
- an op, a request id, a buffer of up to `MAX_REPLY + 64` bytes and a body: a request that fits
  is parsed back as the same op, id and body when it is no larger than `MAX_REQUEST`
  ([`raw_wire.rs:50`](fuzz_targets/raw_wire.rs#L50 "assert_eq!(back, Some")), and a reply that
  fits is answered back with the same status and body.

## Limits

- The net.raw service that acts on these requests is not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_raw_wire/fuzz
cargo +nightly-2026-01-16 fuzz run raw_wire -- -max_total_time=1800
```
