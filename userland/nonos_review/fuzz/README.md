# nonos_review fuzz

cargo-fuzz target for NRV1 reviews in [nonos_review](../README.md)
([`Cargo.toml:17`](Cargo.toml#L17 "NRV1"), [`Cargo.toml:31`](Cargo.toml#L31 "nonos_review")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nrv1`](fuzz_targets/nrv1.rs#L28 "assert") | Refused, or read as the review whose unsigned bytes and signature are the input byte for byte; the reader accepts nothing the writer would not write. | nightly ([list](../../../fuzz/targets.json#L679 "nrv1")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_review/fuzz
cargo +nightly-2026-01-16 fuzz run nrv1
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_review` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_review-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/nrv1/` (140 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. This directory has
no `.gitignore`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
