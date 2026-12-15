# emmc_proofs fuzz

cargo-fuzz target for the eMMC and SD driver reading a hostile host and card, mounted by
[emmc_proofs](../README.md) from capsule_driver_sdhci and the host lists of the kernel
([`Cargo.toml:17`](Cargo.toml#L17 "eMMC"), [`lib.rs:34`](../src/lib.rs#L34 "capsule_driver_sdhci"),
[`lib.rs:26`](../src/lib.rs#L26 "emmc")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`emmc_volume`](fuzz_targets/emmc_volume.rs#L140 "assert") | Every register read and every command answered with the next input bytes: bring-up never panics or hangs (a hang is a libFuzzer timeout); a served disk has sectors, a bus width the host can drive and transfers inside the data region; CSD, CID, OCR, EXT_CSD, the READ/WRITE head check and the host lists hold their bounds alone. | nightly ([list](../../../fuzz/targets.json#L286 "emmc_volume")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/emmc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run emmc_volume
```

CI names each target in `fuzz/targets.json` as crate `userland/emmc_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-emmc_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
