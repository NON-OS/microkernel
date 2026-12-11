# `align`: the kernel alignment helpers

Extracts the alignment helpers of the kernel.

Crate `nonos_align`. Charon lowers it to `align.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Align.lean`. Those files are generated and never edited.

## Entry points

- `buddy_align_up`
- `layout_align_up`
- `layout_align_down`
- `phys_align_up`
- `phys_align_down`

## Proofs

- [`AlignRefinement.lean`](../lean/NonosExtraction/AlignRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only align --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
