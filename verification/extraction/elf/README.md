# `elf`: the bounds of the ELF loader checks

Extracts the bounds checks of the ELF loader. The real kernel source is included via #[path]; nothing is copied or retyped.

Crate `nonos_elf`. Charon lowers it to `elf.llbc`; Aeneas writes the Lean
definitions to `lean/Elf/Types.lean`, `lean/Elf/Funs.lean`, `lean/Elf/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `elf::loader::core::parse_header::bounds::program_header_bounds`
- `elf::loader::core::writable::covers`

## Proofs

- [`ElfBoundsRefinement.lean`](../lean/NonosExtraction/ElfBoundsRefinement.lean)
- [`ElfRefinement.lean`](../lean/NonosExtraction/ElfRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only elf --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
