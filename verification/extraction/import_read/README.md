# `import_read`: Tide direct-read rules

The direct reads of Extracts Tide: the bounds rule (block_device::import_read_rule) and the lend rule (broker::dma::import::lend_rule), each the file that ships.

Crate `nonos_import_read`. Charon lowers it to `import_read.llbc`; Aeneas writes the Lean
definitions to `lean/ImportRead/Types.lean`, `lean/ImportRead/Funs.lean`, `lean/ImportRead/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `import_read_rule::plan`
- `lend_rule::admit`
- `lend_rule::admit_surface`
- `lend_rule::lent_pages`
- `lend_rule::admit_held`

## Proofs

- [`ImportReadRefinement.lean`](../lean/NonosExtraction/ImportReadRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only import_read --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
