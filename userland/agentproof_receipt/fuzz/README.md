# agentproof_receipt fuzz

cargo-fuzz target for the NAPR receipt reader and verifier of [agentproof_receipt](../README.md)
([`Cargo.toml:17`](Cargo.toml#L17 "NAPR"), [`Cargo.toml:31`](Cargo.toml#L31 "agentproof_receipt")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`napr`](fuzz_targets/napr.rs#L38 "assert") | Any bytes: `parse` reads or refuses and `verify` verifies or refuses, never a panic; the trust names an all-zero AK, which no quote key is, so `verify` must refuse every input. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1481 "napr")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/agentproof_receipt/fuzz
cargo +nightly-2026-01-16 fuzz run napr
```

CI names each target in `fuzz/targets.json` as crate `userland/agentproof_receipt` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-agentproof_receipt-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `napr`. These run only by hand.
