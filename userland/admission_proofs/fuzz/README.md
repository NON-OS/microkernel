# admission_proofs fuzz

cargo-fuzz targets for the admission decoders of the kernel, mounted by
[admission_proofs](../README.md), each held against the decoder of the host signer for the same
format ([`Cargo.toml:17`](Cargo.toml#L17 "admission")). They link admission_proofs and `nonos-sign`
([`Cargo.toml:33`](Cargo.toml#L33 "admission_proofs"),
[`Cargo.toml:34`](Cargo.toml#L34 "nonos-sign")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`manifest`](fuzz_targets/manifest.rs#L158 "assert") | Any bytes as a capsule manifest: the kernel decoder never panics and accepts exactly what `decode_manifest` of the signer accepts; what it accepts holds to every count, length, UTF-8, duplicate and capability bound of the format, and the signer writes the same bytes back from what the kernel read (a v3 manifest as the current schema). | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`id_cert`](fuzz_targets/id_cert.rs#L112 "assert") | Any bytes as a NONOS-ID certificate: the kernel decoder never panics and accepts exactly what `decode_cert` of the signer accepts; what it accepts holds to every count, length, validity window and key bound of the format, and the signer writes the same bytes back from what the kernel read. The keys-per-algorithm edge is held by `cert_key_tests.rs`, as a fuzzer seldom writes three well-formed keys of one algorithm. | nightly, seeded ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/admission_proofs/fuzz
python3 seed.py --out corpus/manifest
cargo +nightly-2026-01-16 fuzz run manifest
```

CI names each target in `fuzz/targets.json` as crate `userland/admission_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-admission_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") copies the committed capsule manifests or NONOS-ID certificates, the
bytes the spawn gate reads on a shipping image, into `corpus/<target>/`; the target is the last part
of `--out`. CI runs it before both targets (`seed: true`). The corpus stays out of the tree
(`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
