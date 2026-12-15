# nonos-attest-path fuzz

cargo-fuzz targets for [nonos-attest-path](../README.md), the reader of attestation trailer bytes
that the bootloader, the spawn gate of the kernel and the enroll tool share
([`Cargo.toml:17`](Cargo.toml#L17 "attestation")). Both targets link the crate itself with its
`alloc` feature ([`Cargo.toml:32`](Cargo.toml#L32 "nonos-attest-path")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`v4_parse`](fuzz_targets/v4_parse.rs#L47 "assert") | Any bytes, any expected kind, any proof bound: `parse_v4` never panics, and an accepted trailer is the canonical encoding, `encode_v4` of what was read gives back the input byte for byte. | nightly, seeded ([list](../../fuzz/targets.json#L12 "v4_parse")) |
| [`v3_path`](fuzz_targets/v3_path.rs#L53 "assert") | Against a real depth-8 Poseidon tree, `verify` admits the honest trailer of the enrolled slot and no other byte string; half the inputs flip, extend or cut that honest trailer. | nightly ([list](../../fuzz/targets.json#L37 "v3_path")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd nonos-attest-path/fuzz
python3 seed.py --out corpus/v4_parse
cargo +nightly-2026-01-16 fuzz run v4_parse
```

CI names each target in `fuzz/targets.json` as crate `nonos-attest-path` plus the target name;
[`fuzz_targets.py`](../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]` here
is missing from it. The nightly [`fuzz.yml`](../../.github/workflows/fuzz.yml#L13 "cron") runs the
`ci` entries through [`fuzz-run.sh`](../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
each unless an entry sets [`minutes`](../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`nonos-attest-path-<target>` ([fuzz](../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Write") writes well-formed v4 trailers of every kind into
`corpus/v4_parse/`, so the search starts from bytes the parser accepts. CI runs it before `v4_parse`
(`seed: true`). The corpus stays out of the tree (`.gitignore` line 2, `corpus/`).

`v3_path` builds its tree in the target itself and has no seed.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
