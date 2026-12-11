# `policy`: the user-copy range policy and page permissions

Extracts the user-copy range policy and the page-permission encoding.

Crate `nonos_policy`. Charon lowers it to `policy.llbc`; Aeneas writes the Lean
definitions to `lean/Policy/Types.lean`, `lean/Policy/Funs.lean`, `lean/Policy/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `usercopy::policy::check_range`
- `to_pte_flags`
- `is_wx_violation`

## Proofs

- [`PolicyLibRefinement.lean`](../lean/NonosExtraction/PolicyLibRefinement.lean)
- [`PolicyRefinement.lean`](../lean/NonosExtraction/PolicyRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only policy --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
