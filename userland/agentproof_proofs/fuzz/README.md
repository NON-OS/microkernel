# agentproof_proofs fuzz

cargo-fuzz target for the AgentProof policy file reader, held to `check_file` of
[agentproof_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "AgentProof"),
[`Cargo.toml:31`](Cargo.toml#L31 "agentproof_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`policy_file`](fuzz_targets/policy_file.rs#L25 "fuzz_target") | Any bytes as an AgentProof policy file: refused with a line inside it, or a policy that capsule_linux reads back as the same box; the property lives in `agentproof_proofs::check`. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1477 "policy_file")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/agentproof_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run policy_file
```

CI names each target in `fuzz/targets.json` as crate `userland/agentproof_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-agentproof_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `policy_file`. These run only by hand.
