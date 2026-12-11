/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The second region of the heap, on the extracted code of
`src/memory/heap/manager/sizing.rs`.

`second_region_size` takes an eighth of RAM, capped at `max`, raised to at
least `min`, and rounded down to whole pages. The theorem: for a nonzero page
size it never fails, and the size is whole pages, no more than the larger of
`max` and `min`, and no less than `min` rounded down to whole pages. It holds
for 32- and 64-bit `usize` alike.
-/

import NonosExtraction.ManagerSizing

open Aeneas Aeneas.Std Result
open nonos_x_manager_sizing

set_option linter.hashCommand false

namespace NonosExtraction.HeapSecondRegion

private theorem min_val (x y : Std.U64) :
    (core.cmp.impls.OrdU64.min x y).val = min x.val y.val := by
  simp only [core.cmp.impls.OrdU64.min]
  split <;> rename_i h <;> simp only [UScalar.lt_equiv] at h <;> omega

private theorem max_val (x y : Std.Usize) :
    (core.cmp.impls.OrdUsize.max x y).val = max x.val y.val := by
  simp only [core.cmp.impls.OrdUsize.max]
  split <;> rename_i h <;> simp only [UScalar.lt_equiv] at h <;> omega

/-- **The second region is whole pages, between `min` and `max`.** -/
theorem second_region_is_bounded (ram : Std.U64) (lo hi page : Std.Usize)
    (hp : page.val ≠ 0) :
    ∃ r, sizing.second_region_size ram lo hi page = ok r ∧
      r.val % page.val = 0 ∧ r.val ≤ max hi.val lo.val ∧
      lo.val / page.val * page.val ≤ r.val := by
  have hbits : UScalarTy.Usize.numBits ≤ 64 := by
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*]
  have hhi : hi.val < 2 ^ 64 :=
    lt_of_lt_of_le hi.bv.isLt (Nat.pow_le_pow_right (by decide) hbits)
  obtain ⟨i, hi8, hiv⟩ := UScalar.div_spec ram (y := 8#u64) (by decide)
  have hc1 : (UScalar.cast .U64 hi).val = hi.val := by
    rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simpa [UScalarTy.numBits] using hhi)
  set e := UScalar.cast .Usize (core.cmp.impls.OrdU64.min i (UScalar.cast .U64 hi)) with he
  have hev : e.val ≤ hi.val := by
    rw [he, UScalar.cast_val_eq, min_val, hc1]
    exact le_trans (Nat.mod_le _ _) (Nat.min_le_right _ _)
  set m := core.cmp.impls.OrdUsize.max e lo with hm
  have hmv : m.val = max e.val lo.val := max_val e lo
  obtain ⟨q, hq, hqv⟩ := UScalar.div_spec m (y := page) hp
  have hle : q.val * page.val ≤ m.val := by rw [hqv]; exact Nat.div_mul_le_self _ _
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.mul_spec (x := q) (y := page) (le_trans hle (by
      have := m.bv.isLt; rw [UScalar.max]; simp only [UScalar.val] at this ⊢; omega)))
  refine ⟨r, ?_, ?_, ?_, ?_⟩
  · unfold sizing.second_region_size
    simp only [hi8, lift, bind_tc_ok, ← he, ← hm, hq, hr]
  · rw [hrv]; exact Nat.mul_mod_left _ _
  · rw [hrv]; refine le_trans hle ?_; rw [hmv]; omega
  · rw [hrv, hqv, hmv]
    exact Nat.mul_le_mul_right _ (Nat.div_le_div_right (Nat.le_max_right _ _))

#print axioms NonosExtraction.HeapSecondRegion.second_region_is_bounded

end NonosExtraction.HeapSecondRegion
