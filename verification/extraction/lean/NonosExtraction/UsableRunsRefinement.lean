/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The usable RAM runs of the boot map, on the extracted code of
`src/memory/phys/usable_runs.rs` (proof target E3).

`touches` decides whether a firmware region a device is to reach shares a
byte with usable RAM, and `covers` whether every byte a user page maps is RAM
before the kernel copies through it. For a table holding at most its 128
runs, which `add` keeps:

- `touches` is true exactly when the table overflowed or some held run
  `[s, e)` meets `[start, end)`;
- `covers` is false for an empty range, and otherwise true exactly when the
  table overflowed or one held run contains the whole range.

Neither fails. Past the room kept, both answer yes, as the source says.
-/

import NonosExtraction.ModMemoryPhysUsableRuns.Funs

open Aeneas Aeneas.Std Result
open nonos_m_memory_phys_usable_runs

set_option linter.hashCommand false

namespace NonosExtraction.UsableRuns

open memory.phys.usable_runs

private theorem any_pred {T F : Type} (inst : core.ops.function.FnMut F T Bool) (P : T → Prop)
    [DecidablePred P] (c : F) (hc : ∀ x, inst.call_mut c x = ok (decide (P x), c)) :
    ∀ (xs : List T) (i : Nat), ∃ j,
      NonosExtraction.Std.iterAny inst xs c i = ok (decide (∃ x ∈ xs, P x), j)
  | [], i => ⟨i, by simp [NonosExtraction.Std.iterAny]⟩
  | x :: xs, i => by
    simp only [NonosExtraction.Std.iterAny, hc]
    by_cases hx : P x
    · have : ∃ y ∈ x :: xs, P y := ⟨x, List.mem_cons_self, hx⟩
      rw [decide_eq_true hx, decide_eq_true this]
      exact ⟨i + 1, rfl⟩
    · obtain ⟨j, hj⟩ := any_pred inst P c hc xs (i + 1)
      have e : (∃ y ∈ x :: xs, P y) ↔ ∃ y ∈ xs, P y := by simp [hx]
      rw [decide_eq_false hx, show decide (∃ y ∈ x :: xs, P y) = decide (∃ y ∈ xs, P y) from by
        simp only [e]]
      exact ⟨j, hj⟩

/-- A held run meets `[start, end)`. -/
def Meets (start end1 : Std.U64) (p : Std.U64 × Std.U64) : Prop :=
  p.1.val < end1.val ∧ start.val < p.2.val

/-- A held run contains `[start, end)`. -/
def Holds (start end1 : Std.U64) (p : Std.U64 × Std.U64) : Prop :=
  p.1.val ≤ start.val ∧ end1.val ≤ p.2.val

instance (a b : Std.U64) : DecidablePred (Meets a b) := fun p => by
  unfold Meets; infer_instance
instance (a b : Std.U64) : DecidablePred (Holds a b) := fun p => by
  unfold Holds; infer_instance

private theorem touches_closure (start end1 : Std.U64) (p : Std.U64 × Std.U64) :
    Runs.touches.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut (end1, start) p =
      ok (decide (Meets start end1 p), (end1, start)) := by
  obtain ⟨s, e⟩ := p
  simp only [Runs.touches.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut, Meets]
  by_cases h : s.val < end1.val <;> simp [h, UScalar.lt_equiv] <;> rfl

private theorem covers_closure (start end1 : Std.U64) (p : Std.U64 × Std.U64) :
    Runs.covers.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut (start, end1) p =
      ok (decide (Holds start end1 p), (start, end1)) := by
  obtain ⟨s, e⟩ := p
  simp only [Runs.covers.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut, Holds]
  by_cases h : s.val ≤ start.val <;> simp [h, UScalar.le_equiv] <;> rfl

theorem touches_is_overlap (r : Runs) (start end1 : Std.U64) (hl : r.len.val ≤ 128) :
    memory.phys.usable_runs.Runs.touches r start end1 =
      ok (r.full || decide (∃ p ∈ r.runs.val.take r.len.val, Meets start end1 p)) := by
  obtain ⟨j, hj⟩ := any_pred Runs.touches.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
    (Meets start end1) (end1, start) (touches_closure start end1)
    (r.runs.val.take r.len.val) 0
  unfold Runs.touches
  cases hf : r.full
  · simp [core.array.Array.index, core.ops.index.IndexSlice,
      core.slice.index.SliceIndexRangeToUsizeSlice, core.slice.index.SliceIndexRangeToUsizeSlice.index,
      Array.to_slice, core.slice.Slice.iter,
      core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any, hl, List.slice, hj]
  · simp

theorem covers_is_containment (r : Runs) (start end1 : Std.U64) (hl : r.len.val ≤ 128) :
    memory.phys.usable_runs.Runs.covers r start end1 =
      ok (if end1.val ≤ start.val then false
          else r.full || decide (∃ p ∈ r.runs.val.take r.len.val, Holds start end1 p)) := by
  obtain ⟨j, hj⟩ := any_pred Runs.covers.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
    (Holds start end1) (start, end1) (covers_closure start end1)
    (r.runs.val.take r.len.val) 0
  unfold Runs.covers
  by_cases he : end1.val ≤ start.val
  · simp [he, UScalar.le_equiv]
  · cases hf : r.full
    · simp [he, UScalar.le_equiv, core.array.Array.index, core.ops.index.IndexSlice,
        core.slice.index.SliceIndexRangeToUsizeSlice,
        core.slice.index.SliceIndexRangeToUsizeSlice.index, Array.to_slice, core.slice.Slice.iter,
        core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any, hl, List.slice, hj]
    · simp [he, UScalar.le_equiv]

#print axioms NonosExtraction.UsableRuns.touches_is_overlap
#print axioms NonosExtraction.UsableRuns.covers_is_containment

end NonosExtraction.UsableRuns
