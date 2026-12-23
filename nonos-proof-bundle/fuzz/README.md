# nonos-proof-bundle fuzz

cargo-fuzz target for NPSB1, the proof bundle parser of [nonos-proof-bundle](../README.md) that the
device and the verifier share ([`Cargo.toml:17`](Cargo.toml#L17 "NPSB1")). It links the crate itself
([`Cargo.toml:32`](Cargo.toml#L32 "nonos-proof-bundle")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`parse`](fuzz_targets/parse.rs#L31 "assert") | Any bytes: `parse` never panics, and an accepted bundle is canonical, so writing its entries again with its nonce gives the same bytes. Half the inputs start from a valid bundle with a fresh SHA-256 digest, so the search reaches past the digest check. | nightly ([list](../../fuzz/targets.json#L1314 "parse")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd nonos-proof-bundle/fuzz
cargo +nightly-2026-01-16 fuzz run parse
```

CI names each target in `fuzz/targets.json` as crate `nonos-proof-bundle` plus the target name;
[`fuzz_targets.py`](../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]` here
is missing from it. The nightly [`fuzz.yml`](../../.github/workflows/fuzz.yml#L13 "cron") runs the
`ci` entries through [`fuzz-run.sh`](../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
each unless an entry sets [`minutes`](../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`nonos-proof-bundle-<target>` ([fuzz](../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
