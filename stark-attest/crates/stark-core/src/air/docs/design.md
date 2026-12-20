# The AIR engine: the trait and the monolith

This page covers the AIR trait and why the FRI verifier is fused into one proof.

## The AIR trait

A computation is a trace of `trace_width` columns. An `Air` (`spec.rs`) exposes:

- `log_trace_len`, `trace_width`, `window_size` - the trace shape,
- `constraint_degree` - the highest polynomial degree among the transition
  constraints, in the interpolated columns; the engine sizes the evaluation
  domain and the low-degree bound from it,
- `periodic_columns` - public per-row values (round constants, selectors),
- `transition(window, periodic)` - constraints that must vanish on every trace
  row but the last `window_size - 1`,
- `boundary` - `(column, row, value)` pins.

`prove.rs` / `verify.rs` are the DEEP STARK prover and verifier, generic over
any `Air`; `composition.rs` turns the constraints into one composition
polynomial and sizes the domain. One engine proves any AIR.

## Why a monolith

A FRI proof is checked by re-deriving the fold challenges from the transcript,
opening two values per query per layer under committed roots, folding those
openings with the challenges, and checking the final layer is the constant the
folds land on. Done as separate proofs, the work of the verifier is
`O(queries x layers)`. The monolith fuses all of it into one trace so the
verification is a single STARK whose cost does not grow with the number of
queries or layers.

It is assembled from four pieces:

| File | Role |
|---|---|
| `fused.rs` (`Fused`) | stack heterogeneous-width AIRs into one trace, a per-row selector activating the transitions of one region at a time, verified as one STARK |
| `wired.rs` (`Wired`) | `Fused` plus a grand-product column running a Plonk copy constraint over chosen columns: a public wiring forces cells in different regions to hold equal values |
| `trace_fold.rs` (`TraceFold`) | a FRI fold whose folding challenge is witnessed in trace column zero, so the wiring can bind it |
| `multi_membership.rs` (`opened_cells`) | the `(row, column)` of the committed scalar of each opening, so the wiring can bind it |

The lookup argument (`lookup.rs`, `TupleLookup`) range-checks the query indices.
