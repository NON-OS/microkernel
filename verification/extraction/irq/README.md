# `irq`: the MSI-X bind validator

Extracts the MSI-X interrupt-bind validator. The real kernel source is included via #[path]; nothing is copied or retyped.

Crate `nonos_irq`. Charon lowers it to `irq.llbc`; Aeneas writes the Lean
definitions to `lean/Irq/Types.lean`, `lean/Irq/Funs.lean`, `lean/Irq/FunsExternal_Template.lean`. Those files are generated and never edited.

## Entry points

- `irq::validate::msix::validate_msix_request`

## Proofs

- [`IrqBoundRefinement.lean`](../lean/NonosExtraction/IrqBoundRefinement.lean)
- [`IrqRefinement.lean`](../lean/NonosExtraction/IrqRefinement.lean)
- [`IrqReservedRefinement.lean`](../lean/NonosExtraction/IrqReservedRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only irq --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
