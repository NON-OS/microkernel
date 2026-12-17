# nonos_beacon_light fuzz

cargo-fuzz target for the beacon API readers of
[nonos_beacon_light](../README.md), which settle runs on every light client
answer a beacon host sends. The host, or whoever sits between it and
settle, chooses every byte
([`Cargo.toml:33`](Cargo.toml#L33 "nonos_beacon_light")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`beacon_json`](fuzz_targets/beacon_json.rs#L34 "fuzz_target") | The same bytes read as a bootstrap, a finality update and a list of updates. No reader panics; a bootstrap holds exactly 512 keys, a finality update no next committee, a list at most 128 updates each with one, and extra data at most 32 bytes. | nightly ([list](../../../fuzz/targets.json#L342 "nonos_beacon_light")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_beacon_light/fuzz
cargo +nightly-2026-01-16 fuzz run beacon_json -- -max_len=200000
```

A real bootstrap is about 54 KiB, so `-max_len` must be raised past the
default for the fuzzer to reach a whole committee.

CI names each target in `fuzz/targets.json` as crate `userland/nonos_beacon_light` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails
when a `[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an
entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes").

## Seeds and corpus

The run started from three mainnet answers: the bootstrap at slot
15867904, the first update of period 1937 and a finality update signed in
period 1939. One hour on 2026-12-17, 15079564 runs and no crash, grew it.
The 789 inputs kept in `corpus/beacon_json/` are those under 16 KiB that
cover what the hour reached, with the three answers merged back; they
reach 1151 of the 1184 edges of the whole grown corpus.
