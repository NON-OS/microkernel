# `ct`: the constant-time primitives

Extracts the constant-time comparison primitives. Both of the implementations of the tree are mirrored here, under the module paths they really have, so a theorem can name either one without ambiguity.

Crate `nonos_ct`. Charon lowers it to `ct.llbc`; Aeneas writes the Lean
definitions to `lean/Ct/Types.lean`, `lean/Ct/Funs.lean`, `lean/Ct/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `crypto::util::constant_time::compare::ct_lt_u64`
- `crypto::util::constant_time::compare::ct_gt_u64`
- `security::crypto::constant_time::ops::ct_lt_u64`
- `security::crypto::constant_time::ops::ct_lt_u32`
- `security::crypto::constant_time::ops::ct_gt_u32`
- `security::crypto::constant_time::ops::ct_min_u32`
- `security::crypto::constant_time::ops::ct_max_u32`
- `security::crypto::constant_time::core::ct_select_u32`
- `crypto::util::constant_time::select::ct_select_u8`
- `crypto::util::constant_time::select::ct_select_u16`
- `crypto::util::constant_time::select::ct_select_u32`
- `crypto::util::constant_time::select::ct_select_u64`
- `crypto::util::constant_time::select::ct_select_usize`
- `crypto::util::constant_time::select::ct_select_u64_bit`
- `crypto::util::constant_time::lookup::ct_lookup_u8`
- `crypto::util::constant_time::lookup::ct_lookup_u8_16`
- `crypto::util::constant_time::math::ct_add_u64`
- `crypto::util::constant_time::math::ct_sub_u64`
- `crypto::util::constant_time::math::ct_add_overflow_u64`
- `crypto::util::constant_time::math::ct_popcount_u64`
- `crypto::util::constant_time::math::ct_clz_u64`
- `crypto::util::constant_time::math::ct_bswap_u64`
- `crypto::util::constant_time::math::ct_bswap_u32`
- `crypto::util::constant_time::math::ct_reduce_once_u64`
- `crypto::util::constant_time::math::ct_conditional_negate`
- `crypto::util::constant_time::compare::ct_eq_32`
- `crypto::util::constant_time::compare::ct_eq_64`

## Proofs

- [`CtCompareRefinement.lean`](../lean/NonosExtraction/CtCompareRefinement.lean)
- [`CtEqRefinement.lean`](../lean/NonosExtraction/CtEqRefinement.lean)
- [`CtPrimitivesRefinement.lean`](../lean/NonosExtraction/CtPrimitivesRefinement.lean)
- [`CtRefinement.lean`](../lean/NonosExtraction/CtRefinement.lean)
- [`CtSelectClzRefinement.lean`](../lean/NonosExtraction/CtSelectClzRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only ct --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
