# nonos_aml fuzz

cargo-fuzz target for the AML that capsule_acpi runs over firmware tables, in
[nonos_aml](../README.md): the definition block, the parser, the loader and the interpreter, with
region reads answered from the input ([`Cargo.toml:17`](Cargo.toml#L17 "AML"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos_aml")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`aml`](fuzz_targets/aml.rs#L115 "fuzz_target") | A hostile DSDT or SSDT and hardware behind it: the table loads, every space is connected so each `_REG` runs, and every method is called. Nothing may panic; the interpreter budget (steps, depth, stack, allocation, time) must end each evaluation within the libFuzzer timeout and RSS limit. | nightly, seeded ([list](../../../fuzz/targets.json#L134 "aml")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_aml/fuzz
python3 seed.py --out corpus/aml
cargo +nightly-2026-01-16 fuzz run aml -- -timeout=10 -rss_limit_mb=2048
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_aml` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_aml-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") writes the DSDT and SSDT of the host, when
`/sys/firmware/acpi/tables` exposes them, then a few hand-built method bodies in a good header; CI
seeds the target with it. The timeout and RSS limit come from the comment in
[`Cargo.toml:20`](Cargo.toml#L20 "timeout"). The corpus stays out of the tree (`.gitignore` line 2,
`corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
