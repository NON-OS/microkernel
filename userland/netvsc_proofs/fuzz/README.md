# netvsc_proofs fuzz

A cargo-fuzz target for what the Hyper-V host puts in the netvsc driver's receive buffer, through
the driver source that [netvsc_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "netvsc_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`netvsc_rx`](fuzz_targets/netvsc_rx.rs#L50 "fuzz_target!(") | Nothing panics; a frame or an information buffer [`read`](../../capsule_driver_netvsc/src/rndis.rs#L106 "pub fn read") finds lies inside the message as its own length holds it, and a frame is never empty ([`netvsc_rx.rs:34`](fuzz_targets/netvsc_rx.rs#L34 "a frame lies inside")); a frame sent with the driver's packet header reads back as the same frame ([`netvsc_rx.rs:47`](fuzz_targets/netvsc_rx.rs#L47 "a sent frame reads back")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The VMBus ring, the NVSP handshake and the send path are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/netvsc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run netvsc_rx -- -max_total_time=1800
```
