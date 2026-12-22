# nonos_bt_bond_proofs fuzz

cargo-fuzz target for the bond records a keyring hands back, in
nonos_bt_bond ([`Cargo.toml:17`](Cargo.toml#L17 "bond"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_bond")); see [nonos_bt_bond_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`bond`](fuzz_targets/bond.rs#L36 "assert") | Any keyring contents: a record that reads as a bond, or as this host's IRK, writes back to the bytes it was read from; the store opened over them never panics, holds at most `MAX_BONDS`, each identity once, and only records that write back. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_bt_bond_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run bond
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_bt_bond_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nonos_bt_bond_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 52,095,897 inputs in 120 s without a failure: a
  smoke run, not a fuzzing campaign. Random bytes seldom form a whole record, so the
  round trip is reached far more under the nightly's guided runs. A target checks only
  what its assertions name.
