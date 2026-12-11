# `uefi_attrs`: the UEFI variable attributes

Mirrors `src/arch/x86_64/uefi/types/attributes.rs`: the UEFI variable attribute set, its bit encoding and its queries.

Crate `nonos_uefi_attrs`. Charon lowers it to `uefi.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Uefi.lean`. That file is generated and never edited.

## Entry points

- `variableattributes_empty`
- `variableattributes_bits`
- `variableattributes_from_bits`
- `variableattributes_from_bits_truncate`
- `variableattributes_contains`
- `variableattributes_is_empty`
- `variableattributes_is_non_volatile`
- `variableattributes_is_runtime_access`
- `variableattributes_requires_authentication`
- `variableattributes_intersection`
- `variableattributes_union`

## Proofs

- [`UefiRefinement.lean`](../lean/NonosExtraction/UefiRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only uefi_attrs --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
