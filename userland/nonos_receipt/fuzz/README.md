# nonos_receipt fuzz

A cargo-fuzz target for the readers in [nonos_receipt](../README.md) of a receipt and its bundle, in
the format [abi/receipt_chain.md](../../../abi/receipt_chain.md) names, as a peer or the disk hands
them over ([`Cargo.toml:31`](Cargo.toml#L31 "nonos_receipt")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`receipt_read`](fuzz_targets/receipt_read.rs#L70 "fuzz_target") | Every link and attachment lies inside the bytes; a receipt writes back to exactly its bytes; a bundle writes back to one that reads the same. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

Every input is read as it is, and again framed when its first byte says so
([`receipt_read.rs:35`](fuzz_targets/receipt_read.rs#L35 "fn framed")). Framing writes a well formed
header and seven link heads, with each link body as long as the next input byte names. That way
mutations reach the body readers behind the header and the link heads.

- [`split`](../src/frame.rs#L81 "pub fn split") hands out the header, the links and the rest, each
  inside the bytes, and the attachments it finds are inside the rest.
- [`Receipt::decode`](../src/receipt.rs#L69 "pub fn decode") takes only what
  `encode` writes back byte for byte
  ([`receipt_read.rs:60`](fuzz_targets/receipt_read.rs#L60 "writes back other bytes")), so one
  receipt has one encoding.
- [`Bundle::decode`](../src/bundle/whole.rs#L48 "pub fn decode") reads back the same bundle and
  chain from what it writes
  ([`receipt_read.rs:65`](fuzz_targets/receipt_read.rs#L65 "reads back other")).

## Limits

- The chain is checked only for agreement between a read and a read of what was written, and
  the signature inside the quote is not verified against a key.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_receipt/fuzz
cargo +nightly-2026-01-16 fuzz run receipt_read -- -max_total_time=1800
```
