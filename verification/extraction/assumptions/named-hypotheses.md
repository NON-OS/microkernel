# Library calls under named hypotheses

The library calls of the grant check and the box write check that each theorem
takes as a hypothesis rather than an axiom. This page is part of the register
[`ASSUMPTIONS.md`](../../ASSUMPTIONS.md); `tools/ratchets/stated_externals.py`
and `stated_axioms.py` read both.

## Library calls of the grant check, under named hypotheses

- **`core.slice.Slice.binary_search`**, used by `recall_refines` and
  `check_refines`, **`core.slice.Slice.sort_unstable`** and
  **`alloc.vec.Vec.dedup`**, used by `narrow_refines`. Library calls of
  src/thought/grant that Aeneas has no model of, each declared with no
  equation. What the theorems need of them is not an axiom: each theorem takes
  it as a hypothesis, stated only over input sorted with no repeats.
  `BinarySearchFinds`: `binary_search` returns `Ok` exactly for a member.
  `SortKeepsSorted`: `sort_unstable` leaves the slice as it is.
  `DedupKeepsDistinct`: `dedup` leaves the vector as it is. Each is what the
  Rust standard library documents for that input.

## Library calls of the box write check, under named hypotheses

- **`core.slice.Slice.starts_with`**, used by `under_refines`, and
  **`Iterator::any`** on a slice iterator, used by `may_write_refines`. Library
  calls of userland/capsule_linux boxed/folders.rs that Aeneas has no model
  of. `StartsWithIsPrefix`: `starts_with` on bytes is the prefix test.
  `AnyIsAny`: `any` answers whether the closure says yes of some element, for
  a closure that keeps its state. Each is what the Rust standard library
  documents.
