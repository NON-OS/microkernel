# nsh_ek_proofs fuzz

A cargo-fuzz target for what the nsh registrar reads from a machine before
it trusts it: the EK public area, the EK certificate and its intermediates;
see [nsh_ek_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ek_inputs`](fuzz_targets/ek_inputs.rs) | An EK public area is taken only as template L-1 or L-2, at its exact length; a credential made to a key read has a blob and a secret; no certificate and intermediate lead a key no vendor made to a pinned vendor root. | fuzzed in CI ([list](../../../fuzz/targets.json)) |

[`seed.py`](seed.py) seeds the target with the areas and certificates under
[`../vectors`](../vectors).

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml) pins.

```
cd userland/nsh_ek_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run ek_inputs corpus/ek_inputs
```
