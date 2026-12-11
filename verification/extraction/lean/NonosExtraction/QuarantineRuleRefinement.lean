/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The overlap test of the frame quarantine, on the extracted code of
`src/memory/phys/quarantine_rule.rs`.

The quarantine holds runs of physical memory a failed IOMMU unmap left possibly
reachable by a device (`hardware::broker::dma::import::drop`). Through
`quarantine::holds`, the frame allocator free path (`allocator/alloc.rs`) and
its contiguous free (`allocator/contiguous.rs`) ask `meets` before a range goes
back to the free pool. The theorem says `meets` is true exactly when the range
shares a byte with some held run, with each end taken as `start + len` pinned at
`2^64 - 1` as the code `saturating_add` does, and that it never fails. What
the callers do with the answer, and the lock around the list, are not covered
here.
-/

import NonosExtraction.ModMemoryPhysQuarantineRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_memory_phys_quarantine_rule

set_option linter.hashCommand false

namespace NonosExtraction.QuarantineRule

/-- The end of `[s, s + l)`, pinned at the top of the address space. -/
def runEnd (s l : Nat) : Nat := min (2 ^ 64 - 1) (s + l)

private theorem sat_val (a b : Std.U64) :
    (core.num.U64.saturating_add a b).val = runEnd a.val b.val := by
  simp only [core.num.U64.saturating_add, UScalar.saturating_add, UScalar.val, UScalar.max,
    runEnd]
  rw [BitVec.toNat_ofNat]
  show min (2 ^ 64 - 1) _ % 2 ^ 64 = _
  exact Nat.mod_eq_of_lt (by omega)

/-- Two ranges share a byte. -/
def Meets (start e : Std.U64) (p : Std.U64 × Std.U64) : Prop :=
  start.val < runEnd p.1.val p.2.val ∧ p.1.val < e.val

instance (start e : Std.U64) (p : Std.U64 × Std.U64) : Decidable (Meets start e p) := by
  unfold Meets; infer_instance

private theorem closure_meets (start e : Std.U64) (p : Std.U64 × Std.U64) :
    memory.phys.quarantine_rule.meets.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut
      (start, e) p = ok (decide (Meets start e p), (start, e)) := by
  obtain ⟨s, l⟩ := p
  simp only [memory.phys.quarantine_rule.meets.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut,
    lift, bind_tc_ok, Meets]
  by_cases h : start.val < runEnd s.val l.val <;> simp [sat_val, h] <;> rfl

private theorem any_is_some (start e : Std.U64) :
    ∀ (xs : List (Std.U64 × Std.U64)) (i : Nat), ∃ j,
      NonosExtraction.Std.iterAny
          memory.phys.quarantine_rule.meets.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
          xs (start, e) i =
        ok (decide (∃ p ∈ xs, Meets start e p), j)
  | [], i => ⟨i, by simp [NonosExtraction.Std.iterAny]⟩
  | x :: xs, i => by
    simp only [NonosExtraction.Std.iterAny, closure_meets]
    by_cases hx : Meets start e x
    · have : ∃ p ∈ x :: xs, Meets start e p := ⟨x, List.mem_cons_self, hx⟩
      rw [decide_eq_true hx, decide_eq_true this]
      exact ⟨i + 1, rfl⟩
    · obtain ⟨j, hj⟩ := any_is_some start e xs (i + 1)
      have : (∃ p ∈ x :: xs, Meets start e p) ↔ ∃ p ∈ xs, Meets start e p := by
        simp [hx]
      rw [decide_eq_false hx, show decide (∃ p ∈ x :: xs, Meets start e p) =
        decide (∃ p ∈ xs, Meets start e p) from by simp only [this]]
      exact ⟨j, hj⟩

/-- `meets` is true exactly when `[start, start + len)` shares a byte with a
    held run, both ends pinned at the top of the address space. -/
theorem meets_is_some_run_overlaps (runs : Slice (Std.U64 × Std.U64)) (start len : Std.U64) :
    memory.phys.quarantine_rule.meets runs start len =
      ok (decide (∃ p ∈ runs.val, start.val < runEnd p.1.val p.2.val ∧
        p.1.val < runEnd start.val len.val)) := by
  obtain ⟨j, hj⟩ := any_is_some start (core.num.U64.saturating_add start len) runs.val 0
  simp only [memory.phys.quarantine_rule.meets, lift, bind_tc_ok, core.slice.Slice.iter,
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any, List.drop_zero, hj]
  simp [Meets, sat_val]

#print axioms NonosExtraction.QuarantineRule.meets_is_some_run_overlaps

end NonosExtraction.QuarantineRule
