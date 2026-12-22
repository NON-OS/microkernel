# capsule_acpi_proofs fuzz

cargo-fuzz target for the PROPERTIES wire of capsule_acpi, as
capsule_acpi_proofs mounts it ([`Cargo.toml:17`](Cargo.toml#L17 "PROPERTIES"),
[`Cargo.toml:31`](Cargo.toml#L31 "capsule_acpi_proofs")); see [capsule_acpi_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`props`](fuzz_targets/props.rs#L30 "assert") | Any bytes as a PROPERTIES reply: the reader never panics, and a tree it reads is written back to the very bytes it came from, so the capsule and a client cannot read one reply two ways. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/capsule_acpi_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run props
```

CI names each target in `fuzz/targets.json` as crate `userland/capsule_acpi_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-capsule_acpi_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 124,785,562 inputs in 120 s without a failure: a
  smoke run, not a fuzzing campaign. A target checks only what its assertions name.
