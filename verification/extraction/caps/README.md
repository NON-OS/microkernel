# `caps`: the capability bit logic

Extracts the capability bit logic. The real kernel source is included via #[path]; nothing is copied or retyped.

Crate `nonos_caps`. Charon lowers it to `caps.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Caps.lean`. Those files are generated and never edited.

## Entry points

- `capabilities::bits::has_capability`
- `capabilities::bits::add_capability`
- `capabilities::bits::remove_capability`
- `capabilities::bits::fold_caps`

## Proofs

- [`CapsFateRefinement.lean`](../lean/NonosExtraction/CapsFateRefinement.lean)
- [`CapsFoldRefinement.lean`](../lean/NonosExtraction/CapsFoldRefinement.lean)
- [`CapsResolveRefinement.lean`](../lean/NonosExtraction/CapsResolveRefinement.lean)
- [`CapsRuleRefinement.lean`](../lean/NonosExtraction/CapsRuleRefinement.lean)
- [`CapsSettleRefinement.lean`](../lean/NonosExtraction/CapsSettleRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only caps --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
