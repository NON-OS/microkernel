# intel_display_proofs fuzz

A cargo-fuzz target for the bytes a monitor answers the Intel display driver with over DDC/CI,
through the driver source that [intel_display_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "intel_display_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ddc_reply`](fuzz_targets/ddc_reply.rs#L83 "fuzz_target!(") | Nothing panics; a capabilities string [`Caps::parse`](../../capsule_driver_intel_display/src/ddc/caps.rs#L58 "pub fn parse") takes reads back the same once written as a vcp list ([`ddc_reply.rs:60`](fuzz_targets/ddc_reply.rs#L60 "written back, read back")), and a code with values is a code listed ([`ddc_reply.rs:57`](fuzz_targets/ddc_reply.rs#L57 "a code not listed")); a capabilities reply [`fragment`](../../capsule_driver_intel_display/src/ddc/caps_frame.rs#L46 "pub fn fragment") takes gives only the string its framing holds ([`ddc_reply.rs:71`](fuzz_targets/ddc_reply.rs#L71 "assert_eq!(f, &r")); and a VCP reply [`parse`](../../capsule_driver_intel_display/src/ddc/reply.rs#L36 "pub fn parse") takes gives the values of a whole, checked reply to the control asked ([`ddc_reply.rs:78`](fuzz_targets/ddc_reply.rs#L78 "assert_eq!(got.max")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- Run for 300 s on 2026-12-23, about 37 million inputs, no failure. With a VCP reply taken whatever
  control it echoes as a planted fault, it failed within 6 s.
- The I2C bus, the pacing of requests and the engine are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/intel_display_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ddc_reply -- -max_total_time=1800
```
