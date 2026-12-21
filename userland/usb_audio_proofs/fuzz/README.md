# usb_audio_proofs fuzz

A cargo-fuzz target for the descriptors a USB audio device presents, through the driver source
that [usb_audio_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "usb_audio_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`uac_config`](fuzz_targets/uac_config.rs#L43 "fuzz_target!(") | Nothing panics; a stream [`playback`](../../capsule_driver_usb_audio/src/uac/playback.rs#L22 "pub fn playback") picks from any configuration is a UAC1 or UAC2 setting the descriptors name, on an OUT endpoint ([`uac_config.rs:49`](fuzz_targets/uac_config.rs#L49 "a setting the descriptors name")), and the packets [`timing`](../../capsule_driver_usb_audio/src/uac/timing.rs#L51 "pub fn timing") plans for it never exceed what the endpoint takes ([`uac_config.rs:54`](fuzz_targets/uac_config.rs#L54 "never past the endpoint")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The class requests the driver sends and the isochronous ring are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/usb_audio_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run uac_config -- -max_total_time=1800
```
