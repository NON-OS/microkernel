# rtl8852_proofs fuzz

Cargo-fuzz targets for what the RTL8852BE writes to its driver and for its firmware file, through the driver source that
[rtl8852_proofs](../README.md) mounts by path ([`Cargo.toml:32`](Cargo.toml#L32 "rtl8852_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rx_frame`](fuzz_targets/rx_frame.rs#L43 "fuzz_target!(") | Nothing panics; a frame taken from any receive buffer is a CRC-clean 802.11 frame that lies inside what the card wrote, copied out whole without its FCS, and the efuse is read exactly when the log holds every field it reads. | nightly ([list](../../../fuzz/targets.json)) |
| [`fw_file`](fuzz_targets/fw_file.rs#L61 "assert") | Any firmware file and chip cut, often built whole by [`suit`](fuzz_targets/fw_file_model.rs#L26 "suit"), alone or in a container, then perhaps changed by an octet: nothing panics; a suit chosen lies inside the file, is of the normal or CE type for a cut at or below the chip's, and is the highest such cut the container lists; a header read has one to `MAX_SECTIONS` sections that run on from the header without a gap and end inside the suit. | nightly ([list](../../../fuzz/targets.json)) |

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
  The firmware the driver runs is built into its image, so `fw_file` holds
  the parser to its rules for any file rather than guarding a file read at
  run time.
- On 2026-12-22 a plain build of `fw_file`, with no coverage
  instrumentation, ran 29,629,732 inputs in 121 s without a failure: a smoke
  run, not a fuzzing campaign. The same build failed within two minutes with
  the container taking the lowest cut, and with a header let run past its
  suit.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/rtl8852_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rx_frame -- -max_total_time=1800
```
