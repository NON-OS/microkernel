# nonos_http fuzz

cargo-fuzz targets for the readers in [nonos_http](../README.md) of what a server sends and of the
urls a caller names ([`Cargo.toml:31`](Cargo.toml#L31 "nonos_http")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`response`](fuzz_targets/response.rs#L60 "fuzz_target") | A response taken is final, its field names lowercased, its body no longer than what arrived; a Content-Length body and a chunked one read back exactly. | nightly ([list](../../../fuzz/targets.json)) |
| [`url`](fuzz_targets/url.rs#L27 "fuzz_target") | A url taken is https with a host of 1 to 253 bytes; the segment a clone names its directory after never climbs out of it. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

- **Response:** every input goes to
  [`parse_response`](../src/response/parse.rs#L38 "pub fn parse_response") as it is.
  - An interim answer is never taken
    ([`response.rs:38`](fuzz_targets/response.rs#L38 "interim")).
  - The first byte then picks a head written well formed in front of the rest: chunked, an
    interim 103 ahead of the final answer, or a Content-Length of half the rest. With
    Content-Length, the body must be exactly that half
    ([`response.rs:77`](fuzz_targets/response.rs#L77 "rest[..want]")).
  - One mode chunks the rest in sizes the input picks. The chunked reader must give it back
    whole ([`response.rs:68`](fuzz_targets/response.rs#L68 "body")).
- **Url:** any UTF-8 text goes to [`parse`](../src/url/parse.rs#L33 "pub fn parse"), then to
  [`last_segment`](../src/url/types.rs#L36 "pub fn last_segment"). The segment it returns is
  never empty, `.`, `..`, or a name with a slash
  ([`url.rs:33`](fuzz_targets/url.rs#L33 "contains")).

## Limits

- The reading of a stream as it arrives (`fetch`) is not fuzzed. Only a whole response is.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_http/fuzz
cargo +nightly-2026-01-16 fuzz run response -- -max_total_time=1800
```
