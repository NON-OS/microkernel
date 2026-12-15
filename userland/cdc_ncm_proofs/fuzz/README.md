# cdc_ncm_proofs fuzz

cargo-fuzz target for the CDC-NCM USB Ethernet driver, whose `ncm` module
[cdc_ncm_proofs](../README.md) mounts from capsule_driver_cdc_ncm
([`lib.rs:6`](../src/lib.rs#L6 "capsule_driver_cdc_ncm")). It links that crate with its `fuzzing`
feature and the usbnet proof crate as `nonos_usbnet` ([`Cargo.toml:17`](Cargo.toml#L17 "fuzzing"),
[`Cargo.toml:18`](Cargo.toml#L18 "usbnet_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`cdc_ncm_ntb`](fuzz_targets/cdc_ncm_ntb.rs#L61 "assert") | An NTB of any bytes through `ntb_in::datagrams`, then `recv` on a bound device: never a panic; every datagram lies whole inside the block, past index 0, at least an Ethernet header long, from a header of the negotiated format, at most `MAX_DATAGRAMS`; `recv` hands up exactly those that fit the caller buffer, in order, byte for byte. | nightly, seeded ([list](../../../fuzz/targets.json#L211 "cdc_ncm_ntb")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/cdc_ncm_proofs/fuzz
python3 seed.py --out corpus/cdc_ncm_ntb
cargo +nightly-2026-01-16 fuzz run cdc_ncm_ntb
```

CI names each target in `fuzz/targets.json` as crate `userland/cdc_ncm_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-cdc_ncm_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") writes well-formed blocks as USB NCM 1.0 section 3 lays them out
(NTB16 and NTB32, one and two NDPs, a CRC NDP, a datagram too long for the caller); each input is
the format byte, the 16-bit size word, then the block. CI seeds the target with it.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
