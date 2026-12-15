# marketplace_abi fuzz

cargo-fuzz target for the three documents capsule_market reads from outside, in
[marketplace_abi](../README.md): the signed index, an entry document and a release document
([`Cargo.toml:5`](Cargo.toml#L5 "marketplace")). It links the crate with `canonical-encode`
([`Cargo.toml:21`](Cargo.toml#L21 "canonical-encode")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`documents`](fuzz_targets/documents.rs#L19 "assert") | Each document is read or refused, never a panic; an entry or release document writes back to exactly its bytes; the signed part of an index is the input it was read from. | nightly ([list](../../../fuzz/targets.json#L695 "documents")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/marketplace_abi/fuzz
cargo +nightly-2026-01-16 fuzz run documents
```

CI names each target in `fuzz/targets.json` as crate `userland/marketplace_abi` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-marketplace_abi-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/documents/` (535 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. `.gitignore` line 2
(`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
