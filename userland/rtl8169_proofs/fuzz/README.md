# rtl8169_proofs fuzz

cargo-fuzz targets for the receive path of the rtl8169 driver, whose source
[rtl8169_proofs](../README.md) mounts from capsule_driver_rtl8169
([`lib.rs:35`](../src/lib.rs#L35 "capsule_driver_rtl8169")). They link the proof crate with its
`fuzzing` feature, `nonos_devmodel` and the libc shim ([`Cargo.toml:19`](Cargo.toml#L19 "fuzzing"),
[`Cargo.toml:18`](Cargo.toml#L18 "nonos_devmodel"), [`Cargo.toml:20`](Cargo.toml#L20 "libc_shim")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtl8169_rx`](fuzz_targets/rtl8169_rx.rs#L93 "assert") | `recv_one` over descriptors and interrupt status: never a panic; at most one whole frame copied from its slot within the Ethernet bound and the caller buffer; every slot read handed back; a slot the part owns or an interrupt error leaves the ring where it was. | nightly ([list](../../../fuzz/targets.json#L203 "rtl8169_rx")) |
| [`rtl8169_rx_batch`](fuzz_targets/rtl8169_rx_batch.rs#L112 "assert") | OP_RX_BATCH asked with any number by two callers: one reply a request naming exactly the bytes sent; a whole batch in ring order within `BATCH_MAX_FRAMES` and `BATCH_MAX_BYTES`; the same batch again for the same caller and number; the ring past exactly the slots read. | nightly ([list](../../../fuzz/targets.json#L207 "rtl8169_rx_batch")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/rtl8169_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtl8169_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/rtl8169_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-rtl8169_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.
`rtl8169_rx_batch_model.rs` and `rtl8169_rx_batch_io.rs` are modules of `rtl8169_rx_batch`, not
targets.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
