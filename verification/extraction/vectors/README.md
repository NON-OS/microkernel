# `vectors`: the interrupt vector classification

Extracts the interrupt vector classification of `src/interrupts/idt/`: which vectors are exceptions, IRQs or free for user allocation, and the IRQ-to-vector mapping.

Crate `nonos_vectors`. Charon lowers it to `vectors.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Vectors.lean`. That file is generated and never edited.

## Entry points

- `interrupts::vectors::is_exception`
- `interrupts::vectors::is_irq`
- `interrupts::vectors::is_user_allocatable`
- `interrupts::vectors::irq_to_vector`
- `interrupts::vectors::vector_to_irq`
- `interrupts::vectors::exception_has_error_code`
- `interrupts::vectors::exception_is_fatal`

## Proofs

- [`VectorsRefinement.lean`](../lean/NonosExtraction/VectorsRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only vectors --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
