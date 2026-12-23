# nonos_dev_release_check fuzz

cargo-fuzz target for the sealed index of a listing published on another machine, the input
[nonos_dev_release_check](../README.md) reads in `listed` ([`src/listed.rs:63`](../src/listed.rs#L63 "pub fn listed")).
It links the crate itself ([`Cargo.toml:32`](Cargo.toml#L32 "nonos_dev_release_check")), with
`nonos_ed25519` and `nonos_marketplace_abi` to check what a listing that reads must mean.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`listed`](fuzz_targets/listed.rs#L37 "assert_eq") | Any bytes are read whole or refused, never a panic; a listing that reads also decodes as an index, names the operator key of that index as its publisher, and both the index and its one release verify under that key with the same package hash. | nightly ([list](../../../fuzz/targets.json#L1364 "listed")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_dev_release_check/fuzz
cargo +nightly-2026-01-16 fuzz run listed
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_dev_release_check` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_dev_release_check-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/listed/` (247 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. `.gitignore` line 2
(`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-15); a target checks only what its assertions name.
