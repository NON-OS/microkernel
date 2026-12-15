# admission_proofs fuzz

cargo-fuzz targets for the admission decoders of the kernel, mounted by
[admission_proofs](../README.md), each held against the decoder of the host signer for the same
format ([`Cargo.toml:17`](Cargo.toml#L17 "admission")). They link admission_proofs and `nonos-sign`
([`Cargo.toml:32`](Cargo.toml#L32 "admission_proofs"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos-sign")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`manifest`](fuzz_targets/manifest.rs#L30 "assert") | Any bytes as a capsule manifest: the kernel decoder never panics and accepts exactly what `decode_manifest` of the signer accepts. | nightly, seeded ([list](../../../fuzz/targets.json#L75 "manifest")) |
| [`id_cert`](fuzz_targets/id_cert.rs#L30 "assert") | Any bytes as a NONOS-ID certificate: the kernel decoder never panics and accepts exactly what `decode_cert` of the signer accepts. | nightly, seeded ([list](../../../fuzz/targets.json#L80 "id_cert")) |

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
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-admission_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") copies the committed capsule manifests or NONOS-ID certificates, the
bytes the spawn gate reads on a shipping image, into `corpus/<target>/`; the target is the last part
of `--out`. CI runs it before both targets (`seed: true`). The corpus stays out of the tree
(`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
