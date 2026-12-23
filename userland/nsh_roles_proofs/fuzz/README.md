# nsh_roles_proofs fuzz

cargo-fuzz targets for the parsers of nsh_roles: the role table `nsh-policy/1` and the revocation
list `nsh-revoke/1`, which a host reads from storage it does not fully trust before their signatures
are checked ([`Cargo.toml:17`](Cargo.toml#L17 "nsh-policy"),
[`Cargo.toml:35`](Cargo.toml#L35 "nsh_roles")); see [nsh_roles_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nsh_policy`](fuzz_targets/nsh_policy.rs#L34 "assert") | A parsed table names one fleet, a revocation age and session lengths in range, ascending disjoint key lists and ascending roles with no forbidden capability; its signed bytes are all before the signature. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1517 "nsh_policy")) |
| [`nsh_revoke`](fuzz_targets/nsh_revoke.rs#L29 "assert") | A parsed list names one fleet and at most 4096 grant ids, ascending and none zero; its signed bytes are all before the signature. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1521 "nsh_revoke")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_roles_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run nsh_policy
```

CI names each target in `fuzz/targets.json` as crate `userland/nsh_roles_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nsh_roles_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes valid role tables and revocation lists into
`corpus/<target>/` under `--out` (default `corpus`). No target is seeded in CI. The corpus stays out
of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `nsh_policy`, `nsh_revoke`. These run only by hand.
