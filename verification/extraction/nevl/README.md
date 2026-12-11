# `nevl`: the NEVL log header decoder

The header decoder of the NEVL log, compiled from userland/the source of nonos_eventlog for extraction: the exact files the city reads logs with.

Crate `nonos_nevl`. Charon lowers it to `nevl.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Nevl.lean`. Those files are generated and never edited.

## Entry points

- `header_decode`
- `record_head_decode`
- `record_head_to_bytes`
- `receipt_encode`
- `receipt_decode`

## Proofs

- [`NevlRefinement.lean`](../lean/NonosExtraction/NevlRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only nevl --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
