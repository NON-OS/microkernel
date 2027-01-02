# nonos-proof-verify fuzz

cargo-fuzz targets for the readers of untrusted input in [nonos-proof-verify](../README.md): the
trailer, with the full check behind it, STARK included, and the policy transcript
([`Cargo.toml:18`](Cargo.toml#L18 "trailer")). They link the verifier, the attestation path reader
and the proof ABI ([`Cargo.toml:32`](Cargo.toml#L32 "nonos-proof-verify"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos-attest-path"),
[`Cargo.toml:34`](Cargo.toml#L34 "nonos_proof_abi")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`trailer`](fuzz_targets/trailer.rs#L68 "assert") | Against a real enrollment (capsule A of the test fixture, a real STARK), the whole check admits only the honest trailer, and the slot reader never panics; most inputs flip, extend or cut the honest v4 trailer or the honest development path. | not fuzzed in CI ([list](../../fuzz/targets.json#L1790 "trailer")) |
| [`transcript`](fuzz_targets/transcript.rs#L49 "assert") | `read_transcript` never panics, and an accepted transcript names a root its own slots rebuild; an edit of the real fixture transcript is accepted only when the slots still give the recorded root. | not fuzzed in CI ([list](../../fuzz/targets.json#L1794 "transcript")) |
| [`format8`](fuzz_targets/format8.rs#L64 "stark") | The format 8 proof parser behind the whole check: behind the honest kernel path, a proof after a format 8 header or an edit of a real format 8 proof is refused at the STARK stage and never passes, with or without development trailers. | nightly, 30 min ([list](../../fuzz/targets.json#L11 "format8")) |
| [`device`](fuzz_targets/device.rs#L26 "assert") | Raw device entries: what `decode_device` accepts, `encode_device` writes back to the same bytes. | nightly, 1 min, seeded ([list](../../fuzz/targets.json#L6 "device")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd nonos-proof-verify/fuzz
cargo +nightly-2026-01-16 fuzz run trailer
```

CI names each target in `fuzz/targets.json` as crate `nonos-proof-verify` plus the target name;
[`fuzz_targets.py`](../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]` here
is missing from it. The nightly [`fuzz.yml`](../../.github/workflows/fuzz.yml#L13 "cron") runs the
`ci` entries through [`fuzz-run.sh`](../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
each unless an entry sets [`minutes`](../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`nonos-proof-verify-<target>` ([fuzz](../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `trailer`, `transcript`. These run only by hand.
- `fuzz/targets.json` lists `device` with `seed: true`
  ([list](../../fuzz/targets.json#L16 "seed")), but this directory has no `seed.py`, so `fuzz-run.sh`
  fails at its seed step for this target ([seed step](../../nonos-ci/fuzz-run.sh#L30 "seed.py")).
