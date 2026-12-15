# world_record fuzz

cargo-fuzz targets for the records of the world in [world_record](../README.md): decode, verify and
reconciliation ([`Cargo.toml:4`](Cargo.toml#L4 "decode"),
[`Cargo.toml:16`](Cargo.toml#L16 "testing")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`world_decode`](fuzz_targets/world_decode.rs#L51 "assert") | Any bytes, or a real record overlaid from byte 8: an accepted record encodes back to its signed part, and its lengths add up to the input. | nightly ([list](../../../fuzz/targets.json#L639 "world_decode")) |
| [`world_verify`](fuzz_targets/world_verify.rs#L43 "assert") | A real signed record with input bytes flipped in: any change refused, the unchanged record taken. | nightly ([list](../../../fuzz/targets.json#L643 "world_verify")) |
| [`world_recon`](fuzz_targets/world_recon.rs#L80 "assert") | Two stores filled from a pool of signed records end with the same set, and a second pass sends nothing. | nightly ([list](../../../fuzz/targets.json#L647 "world_recon")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/world_record/fuzz
cargo +nightly-2026-01-16 fuzz run world_decode
```

CI names each target in `fuzz/targets.json` as crate `userland/world_record` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-world_record-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
