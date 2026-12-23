# stark-attest fuzz

cargo-fuzz targets for the STARK verifier of [stark-attest](../README.md), linked as `nonos-stark`
from `crates/stark-core` ([`Cargo.toml:12`](Cargo.toml#L12 "nonos-stark")). Each feeds attacker
bytes to a verifier entry point and asserts nothing beyond the absence of a panic, overflow or
out-of-bounds read.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`trailer`](fuzz_targets/trailer.rs#L11 "fuzz_target") | No panic in `verify_attestation_trailer` on any root (the first 32 bytes) and any trailer; the comment calls it the entry point every consumer runs on attacker bytes. | nightly ([list](../../fuzz/targets.json#L226 "trailer")) |
| [`proof_ext`](fuzz_targets/proof_ext.rs#L7 "fuzz_target") | No panic in `deserialize_proof_ext` on any bytes: length fields, nested paths and field element canonicality all attacker controlled. | not fuzzed in CI ([list](../../fuzz/targets.json#L1481 "proof_ext")) |
| [`aggregate`](fuzz_targets/aggregate.rs#L10 "fuzz_target") | No panic in `verify_aggregate` on any root and blob: the header and entry framing carry counts and offsets the input chooses, and the parse must refuse them without reading past the blob. | not fuzzed in CI ([list](../../fuzz/targets.json#L1477 "aggregate")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd stark-attest/fuzz
cargo +nightly-2026-01-16 fuzz run trailer
```

CI names each target in `fuzz/targets.json` as crate `stark-attest` plus the target name;
[`fuzz_targets.py`](../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]` here
is missing from it. The nightly [`fuzz.yml`](../../.github/workflows/fuzz.yml#L13 "cron") runs the
`ci` entries through [`fuzz-run.sh`](../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
each unless an entry sets [`minutes`](../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`stark-attest-<target>` ([fuzz](../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `proof_ext`, `aggregate`. These run only by hand.
- This directory has no `Cargo.lock` in the tree; `.gitignore` lists it, so a build resolves
  dependencies afresh.
