# nonos_nox_meter fuzz

cargo-fuzz target for the records the meter keeps on disk, in [nonos_nox_meter](../README.md)
([`Cargo.toml:5`](Cargo.toml#L5 "meter"), [`Cargo.toml:20`](Cargo.toml#L20 "nonos_nox_meter")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`state`](fuzz_targets/state.rs#L20 "assert") | State file, order table, owned table, one order, one owned row and a kept escrow offer: each reader refuses or reads without a panic, and what it reads writes back to the very bytes. | nightly ([list](../../../fuzz/targets.json#L699 "state")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_nox_meter/fuzz
cargo +nightly-2026-01-16 fuzz run state
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_nox_meter` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_nox_meter-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/state/` (102 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. `.gitignore` line 2
(`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
