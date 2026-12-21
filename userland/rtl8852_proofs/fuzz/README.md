# rtl8852_proofs fuzz

A cargo-fuzz target for what the RTL8852BE writes to its driver, through the driver source that
[rtl8852_proofs](../README.md) mounts by path ([`Cargo.toml:31`](Cargo.toml#L31 "rtl8852_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rx_frame`](fuzz_targets/rx_frame.rs#L43 "fuzz_target!(") | Nothing panics; a frame taken from any receive buffer is a CRC-clean 802.11 frame that lies inside what the card wrote, copied out whole without its FCS, and the efuse is read exactly when the log holds every field it reads. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks what the rest is:

- a receive buffer, with room for up to 254 * 64 bytes of frame: when
  [`take`](../../capsule_driver_rtl8852be/src/rx/frame.rs#L27 "pub fn take") takes a frame,
  its info word marks it whole, its descriptor names an 802.11 frame with no CRC or ICV error,
  the frame lies inside what the card wrote
  ([`rx_frame.rs:19`](fuzz_targets/rx_frame.rs#L19 "inside what the card wrote")), and the
  bytes copied out are the frame's, its FCS left behind
  ([`rx_frame.rs:40`](fuzz_targets/rx_frame.rs#L40 "assert_eq!(&out[..n]"));
- an efuse log: [`map::parse`](../../capsule_driver_rtl8852be/src/efuse/map.rs#L43 "pub fn parse")
  reads it exactly when it reaches the last field it takes
  ([`rx_frame.rs:55`](fuzz_targets/rx_frame.rs#L55 "read exactly when")).

## Limits

- The rings, the firmware download and the modelled chip are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/rtl8852_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rx_frame -- -max_total_time=1800
```
