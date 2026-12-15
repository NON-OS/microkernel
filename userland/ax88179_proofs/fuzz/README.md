# ax88179_proofs fuzz

cargo-fuzz targets for the receive and status paths of the AX88179 USB Ethernet driver, whose `ax`
module [ax88179_proofs](../README.md) mounts from capsule_driver_ax88179
([`lib.rs:6`](../src/lib.rs#L6 "capsule_driver_ax88179")). They link that crate with its `fuzzing`
feature and the usbnet proof crate as `nonos_usbnet` ([`Cargo.toml:18`](Cargo.toml#L18 "fuzzing"),
[`Cargo.toml:19`](Cargo.toml#L19 "usbnet_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ax88179_rx`](fuzz_targets/ax88179_rx.rs#L52 "assert") | A bulk IN transfer of any bytes through `rx_header::parse` and `recv` on a bound chip: never a panic; the frames equal those of the model written from the Linux parser, each after its pad and before the table, 14 to 1514 bytes, at most `SPANS_MAX`, none from a lying trailer; `recv` hands up each frame that fits the caller buffer byte for byte. | nightly, seeded ([list](../../../fuzz/targets.json#L224 "ax88179_rx")) |
| [`ax88179_status`](fuzz_targets/ax88179_status.rs#L65 "assert") | Status endpoint reports of any length through `link_hint` and `watch`, any interrupt wMaxPacketSize, a PHY saying anything or failing: never a panic; a report under 8 bytes refused and counted; at most one packet a look; the link only from what the PHY says. | nightly ([list](../../../fuzz/targets.json#L229 "ax88179_status")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ax88179_proofs/fuzz
python3 seed.py --out corpus/ax88179_rx
cargo +nightly-2026-01-16 fuzz run ax88179_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/ax88179_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-ax88179_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") writes transfers framed as the chip frames them (2-byte pad, frames
padded to 8 bytes, a table of 32-bit entries, the trailer); each input is a flags byte, the 16-bit
caller buffer size, then the transfer. CI seeds `ax88179_rx` with it.

`fuzz_targets/ax88179_status_model.rs` is a module of `ax88179_status`, not a target.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
