# ufs_proofs fuzz

cargo-fuzz target for the UFS driver reading a hostile host and device, mounted by
[ufs_proofs](../README.md) from capsule_driver_ufs ([`Cargo.toml:17`](Cargo.toml#L17 "UFS"),
[`lib.rs:24`](../src/lib.rs#L24 "capsule_driver_ufs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ufs_volume`](fuzz_targets/ufs_volume.rs#L113 "assert") | Every register read and doorbell answered from the input: bring-up never panics or hangs; a served unit has 512 or 4096-byte blocks, a size that fits 64 bits, single-level LUNs named once and ascending, and transfers inside the data region; REPORT LUNS, READ CAPACITY, sense and response readers hold the same bounds alone. | nightly ([list](../../../fuzz/targets.json#L282 "ufs_volume")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ufs_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ufs_volume
```

CI names each target in `fuzz/targets.json` as crate `userland/ufs_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-ufs_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
