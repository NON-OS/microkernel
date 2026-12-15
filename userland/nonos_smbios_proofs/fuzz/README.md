# nonos_smbios_proofs fuzz

cargo-fuzz target for the SMBIOS entry point and structure table readers, mounted by
[nonos_smbios_proofs](../README.md) from nonos_smbios and the kernel copy
([`Cargo.toml:17`](Cargo.toml#L17 "SMBIOS"), [`lib.rs:24`](../src/lib.rs#L24 "nonos_smbios")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`smbios`](fuzz_targets/smbios.rs#L54 "assert") | No reader panics; an accepted entry point sums to zero; the kernel copies at most `ENTRY_MAX` bytes and a table span never empty, over `TABLE_MAX` or wrapping; every structure and string lies inside the table; shown text is printable ASCII within `MAX_TEXT`. | nightly ([list](../../../fuzz/targets.json#L265 "smbios")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_smbios_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run smbios
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_smbios_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_smbios_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
