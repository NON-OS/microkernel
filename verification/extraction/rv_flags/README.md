# `rv_flags`: the RISC-V page-table flags

Mirrors `src/arch/riscv64/mmu/attributes/flags.rs`.

Crate `nonos_rv_flags`. Charon lowers it to `rv.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/RvFlags.lean`. Those files are generated and never edited.

## Entry points

- `pteflags_new`
- `pteflags_from_bits`
- `pteflags_bits`
- `pteflags_is_valid`
- `pteflags_is_leaf`
- `pteflags_is_readable`
- `pteflags_is_writable`
- `pteflags_is_executable`
- `pteflags_is_user`
- `pteflags_valid`
- `pteflags_readable`
- `pteflags_writable`
- `pteflags_executable`
- `pteflags_user`
- `pteflags_global`
- `pteflags_accessed`
- `pteflags_dirty`

## Proofs

- [`RvFlagsRefinement.lean`](../lean/NonosExtraction/RvFlagsRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only rv_flags --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
