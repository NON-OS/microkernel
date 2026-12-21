# rndis_proofs fuzz

A cargo-fuzz target for what an RNDIS device sends its driver, through the driver source that
[rndis_proofs](../README.md) mounts by path ([`Cargo.toml:31`](Cargo.toml#L31 "rndis_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rndis_rx`](fuzz_targets/rndis_rx.rs#L58 "fuzz_target!(") | Nothing panics; every frame found in a bulk transfer lies inside it, after its message's header and in order, and is an Ethernet frame's length; a frame the driver wraps is found again whole; and a status or keepalive is taken only when its length holds. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks what the rest is:

- a bulk IN transfer: each range
  [`frames`](../../capsule_driver_rndis/src/rndis/batch.rs#L35 "pub fn frames") queues lies
  inside the transfer, past the header of its own message and after the frame before it
  ([`rndis_rx.rs:41`](fuzz_targets/rndis_rx.rs#L41 "a frame lies inside"));
- a frame of any Ethernet length: the message
  [`wrap`](../../capsule_driver_rndis/src/rndis/packet.rs#L46 "pub fn wrap") writes for it, at
  any packet size, gives that frame back and nothing else
  ([`rndis_rx.rs:20`](fuzz_targets/rndis_rx.rs#L20 "found again"));
- a control message:
  [`from_device`](../../capsule_driver_rndis/src/rndis/from_device.rs#L40 "pub fn from_device")
  takes a media status or a keepalive only when its MessageLength fits what came and its header
  ([`rndis_rx.rs:21`](fuzz_targets/rndis_rx.rs#L21 "taken only when its length")).

## Limits

- The control requests the driver sends, and the USB transfers around them, are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/rndis_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rndis_rx -- -max_total_time=1800
```
