# `paging`: the page-descriptor backends

Extracts the page-descriptor backends. The real kernel source is included via #[path]; nothing is copied or retyped.

Crate `nonos_paging`. Charon lowers it to `paging.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Paging.lean`. Those files are generated and never edited.

## Entry points

- `arch::paging::descriptor::x86_64::leaf`
- `arch::paging::descriptor::x86_64::table`
- `arch::paging::descriptor::x86_64::is_present`
- `arch::paging::descriptor::x86_64::is_block`
- `arch::paging::descriptor::x86_64::address`
- `arch::paging::descriptor::x86_64::is_writable`
- `arch::paging::descriptor::x86_64::is_executable`
- `arch::paging::descriptor::x86_64::is_user`
- `arch::paging::descriptor::x86_64::table_grants_user`
- `arch::paging::descriptor::aarch64::read::is_present`
- `arch::paging::descriptor::aarch64::read::is_block`
- `arch::paging::descriptor::aarch64::read::address`
- `arch::paging::descriptor::aarch64::read::is_writable`
- `arch::paging::descriptor::aarch64::read::is_executable`
- `arch::paging::descriptor::aarch64::read::is_user`
- `arch::paging::descriptor::aarch64::read::table_grants_user`
- `aarch64_leaf`
- `aarch64_table`

## Proofs

- [`PagingRefinement.lean`](../lean/NonosExtraction/PagingRefinement.lean)
- [`PagingTypesPermissionsConvertRefinement.lean`](../lean/NonosExtraction/PagingTypesPermissionsConvertRefinement.lean)
- [`PagingTypesPermissionsFlagsRefinement.lean`](../lean/NonosExtraction/PagingTypesPermissionsFlagsRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only paging --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
