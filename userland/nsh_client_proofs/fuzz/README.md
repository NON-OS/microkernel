# nsh_client_proofs fuzz

cargo-fuzz targets for nsh_client: the client state machine fed server bytes at each stage, sealed
with the right keys where a stage needs them, and the record checker
([`Cargo.toml:17`](Cargo.toml#L17 "nsh_client"), [`Cargo.toml:36`](Cargo.toml#L36 "nsh_client"),
[`Cargo.toml:37`](Cargo.toml#L37 "nsh_client_proofs"),
[`Cargo.toml:38`](Cargo.toml#L38 "nsh_wire")); see [nsh_client_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nsh_client_feed`](fuzz_targets/nsh_client_feed.rs#L35 "assert") | The first byte picks the stage: a credential is sent exactly when the oracle says every host check passed; at most one `USER_AUTH`, never before the attestation check said yes. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1501 "nsh_client_feed")) |
| [`nsh_record_verify`](fuzz_targets/nsh_record_verify.rs#L67 "assert") | A record, or a good record edited by position and XOR: a changed record is never complete; the unchanged ones give their known verdicts. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1505 "nsh_record_verify")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_client_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run nsh_client_feed
```

CI names each target in `fuzz/targets.json` as crate `userland/nsh_client_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nsh_client_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes one input of each shape into `corpus/<target>/` under `--out`
(default `corpus`). No target is seeded in CI. The corpus stays out of the tree (`.gitignore` line
2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `nsh_client_feed`, `nsh_record_verify`. These run only by hand.
