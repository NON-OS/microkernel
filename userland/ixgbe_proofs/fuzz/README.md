# ixgbe_proofs fuzz

cargo-fuzz target for the receive path of the ixgbe (82599, X540, X550) driver, capsule_driver_ixgbe,
whose source [ixgbe_proofs](../README.md) mounts ([`lib.rs:29`](../src/lib.rs#L29 "capsule_driver_ixgbe")).
It links the proof crate with its `fuzzing` feature, the device model `nonos_devmodel` for a fake
BAR, and the libc shim of the proof crate ([`Cargo.toml:17`](Cargo.toml#L17 "fuzzing"),
[`Cargo.toml:18`](Cargo.toml#L18 "nonos_devmodel"), [`Cargo.toml:19`](Cargo.toml#L19 "libc_shim")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ixgbe_rx`](fuzz_targets/ixgbe_rx.rs#L85 "assert") | Whatever the part writes back into the RX ring and its buffers, through `consume` and `take_batch`, with `rx_wb::parse` over the advanced descriptors: never a panic; a slot taken only with DD set, in ring order, rearmed with its own buffer; a frame only from a whole, error-free descriptor that does not end a split frame, 1 to `MAX_ETHERNET_FRAME` bytes of its own slot, checked against the model in `ixgbe_rx_model.rs`; a batch inside the caller limits. Ported from `igb_rx`: the two drivers share the advanced descriptor layout. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ixgbe_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ixgbe_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/ixgbe_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-ixgbe_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). `ixgbe_rx_model.rs` in
`fuzz_targets/` is a module the target includes, not a target.

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 3,267,797 inputs in 120 s without a failure: a
  smoke run, not a fuzzing campaign. A target checks only what its assertions name.
