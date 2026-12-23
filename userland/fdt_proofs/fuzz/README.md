# fdt_proofs fuzz

cargo-fuzz target for the flattened device tree parser of the kernel and the walkers over it,
mounted by [fdt_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "flattened"),
[`Cargo.toml:31`](Cargo.toml#L31 "fdt_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`fdt`](fuzz_targets/fdt.rs#L41 "assert") | The parser and every walker and finder the boot path calls: none panics or loops; an accepted blob is no larger than the input or `MAX_BLOB` and its blocks lie inside it; every node body, property name and value lies inside its block; no node is deeper than `MAX_DEPTH`; a finder never reports more entries than the caller array holds. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`aic_irq`](fuzz_targets/aic_irq.rs#L28 "assert") | The interrupt specifier of an Apple AIC: what is taken is 12 or 16 bytes of kind 0 with fields an event can name, and written out again it is the same bytes. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/fdt_proofs/fuzz
python3 seed.py --out corpus/fdt
cargo +nightly-2026-01-16 fuzz run fdt
```

CI names each target in `fuzz/targets.json` as crate `userland/fdt_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-fdt_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") writes the real device trees the proofs already read: QEMU virt with
GICv2, GICv3 and an SMMUv3, and the Raspberry Pi 4. CI seeds the target with it. The corpus stays
out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
