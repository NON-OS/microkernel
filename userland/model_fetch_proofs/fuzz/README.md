# model_fetch_proofs fuzz

A cargo-fuzz target for the head of the answer a mirror sends the model fetcher, through the
fetcher's own reader, mounted here by path as it ships.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`http_head`](fuzz_targets/http_head.rs#L31 "fuzz_target!(") | Nothing panics; a range [`parse`](../../capsule_model_fetch/src/http/head.rs#L32 "pub fn parse") takes starts before its total ([`http_head.rs:34`](fuzz_targets/http_head.rs#L34 "a range from")), and a head it takes, written back as a status line and the headers the file is judged by, reads back the same ([`http_head.rs:51`](fuzz_targets/http_head.rs#L51 "location, coding")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- Reading the head off the TLS stream, the body and the judgement of the file are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/model_fetch_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run http_head -- -max_total_time=1800
```
