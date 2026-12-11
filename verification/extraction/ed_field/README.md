# `ed_field`: ed25519 field comparison

Mirrors `src/crypto/asymmetric/ed25519/field/` and the shared constant-time module, so a theorem can check that ed25519 `ct_eq_32` reaches the fenced shared implementation and has not grown a second one.

Crate `nonos_ed_field`. Charon lowers it to `ed_field.llbc`; Aeneas writes the Lean
definitions to `lean/EdField/Types.lean`, `lean/EdField/Funs.lean`, `lean/EdField/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `ed25519_ct_eq_32`
- `shared_ct_eq_32`

## Proofs

- [`CtEqRefinement.lean`](../lean/NonosExtraction/CtEqRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only ed_field --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
