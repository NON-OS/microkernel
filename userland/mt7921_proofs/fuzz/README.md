# mt7921_proofs fuzz

Cargo-fuzz targets for the receive buffers the MT7921 writes and for its firmware files, through the driver source that
[mt7921_proofs](../README.md) mounts by path ([`Cargo.toml:31`](Cargo.toml#L31 "mt7921_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`mt7921_rx`](fuzz_targets/mt7921_rx.rs#L27 "fuzz_target!(") | Nothing panics; a frame [`rxd::parse`](../../capsule_driver_mt7921/src/mac/rxd.rs#L38 "pub fn parse") takes from any buffer, at any antenna mask, ends exactly at the buffer's end ([`mt7921_rx.rs:30`](fuzz_targets/mt7921_rx.rs#L30 "ends at the buffer")), starts past the six fixed words and is at least ten bytes, and its signal is below zero. | nightly ([list](../../../fuzz/targets.json)) |
| [`fw_images`](fuzz_targets/fw_images.rs#L76 "assert") | Any ROM patch and RAM code file, often laid out as the files are, with header and trailer counting their records: nothing panics; each patch section is of the information type, not empty, and inside the file; the RAM regions, at most `MAX_REGIONS`, run back to back from the start and end before their own records. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The rings, the MCU messages and the firmware download are not fuzzed here;
  `fw_images` reads the files' layout only, not the download that sends them.
- On 2026-12-22 a plain build of `fw_images`, with no coverage
  instrumentation, ran 99,403,532 inputs in 121 s without a failure: a smoke
  run, not a fuzzing campaign. The same build failed within two minutes with
  a patch section let run past the file, and with a RAM region let run into
  its own records.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/mt7921_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run mt7921_rx -- -max_total_time=1800
```
