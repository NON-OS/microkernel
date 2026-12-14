/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Merging a freed range into the range above it keeps the free set**: the
first merge block of `VaWindow::release` in
`src/hardware/broker/va_window.rs`. `va_merge_next_spec`: when the range
at index `at` is `(start, end)` and the list is well formed, the block
returns a well formed list that frees exactly the same addresses, whose
range at `at` still starts at `start`, whether or not the range above
starts at `end`; it is the list with that range merged into the one at
`at` when it does, and the list unchanged when it does not.
-/

import NonosExtraction.IovaMergeListRefinement
import NonosExtraction.ModHardwareBrokerVaWindow.Funs
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem va_merge_next_spec (v : alloc.vec.Vec (Std.U64 × Std.U64)) (at1 i : Std.Usize)
    (start end1 : Std.U64) (P : Nat → Prop) (hwf : Wf v.val) (hc : ∀ a, Cov v.val a ↔ P a)
    (hat : at1.val < v.val.length) (hs : v.val[at1.val]'hat = (start, end1))
    (hi : i.val = at1.val + 1) :
    (if i < alloc.vec.Vec.len v then do
        let (i2, _) ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (Std.U64 ×
          Std.U64)) v i
        if i2 = end1 then do
            let ((_, i3), v2) ← alloc.vec.Vec.remove Global v i
            let ((i4, _), index_mut_back) ←
              alloc.vec.Vec.index_mut (core.slice.index.SliceIndexUsizeSlice
                (Std.U64 × Std.U64)) v2 at1
            ok (index_mut_back (i4, i3))
          else ok v
      else ok v) ⦃ v1 => ∃ h : at1.val < v1.val.length, Wf v1.val ∧ (∀ a, Cov v1.val a ↔ P a) ∧
        (v1.val[at1.val]'h).1 = start ∧
        ((∃ hj : at1.val + 1 < v.val.length, (v.val[at1.val + 1]'hj).1 = end1 ∧
            v1.val = (v.val.eraseIdx (at1.val + 1)).set at1.val
              ((v.val[at1.val]'hat).1, (v.val[at1.val + 1]'hj).2)) ∨
          ((∀ hj : at1.val + 1 < v.val.length, (v.val[at1.val + 1]'hj).1 ≠ end1) ∧ v1 = v)) ⦄ := by
  have hs1 : (v.val[at1.val]'hat).1 = start := by rw [hs]
  split_ifs with hlt
  · have hj : at1.val + 1 < v.val.length := by simp [alloc.vec.Vec.len] at hlt; omega
    rcases hq : (v.val[at1.val + 1]'hj) with ⟨p1, p2⟩
    have e1 : alloc.vec.Vec.index_usize v i = ok (p1, p2) := by
      simp [alloc.vec.Vec.index_usize, hi, hj, hq]
    simp only [alloc.vec.Vec.index_slice_index, alloc.vec.Vec.index_mut_slice_index]
    rw [e1]
    simp only [bind_tc_ok]
    change (if p1 = end1 then _ else ok v) ⦃ _ ⦄
    by_cases h3 : p1 = end1
    · rw [if_pos h3]
      have hiv : i.val < v.val.length := by omega
      simp only [alloc.vec.Vec.remove, dif_pos hiv, bind_tc_ok]
      change (do
        let ((i4, _), index_mut_back) ← alloc.vec.Vec.index_mut_usize
          (⟨v.val.eraseIdx i.val, _⟩ : alloc.vec.Vec (Std.U64 × Std.U64)) at1
        ok (index_mut_back (i4, (v.val[i.val]'hiv).2))) ⦃ _ ⦄
      have hb : at1.val < (v.val.eraseIdx i.val).length := by
        simp [List.length_eraseIdx, hiv]; omega
      step
      have hm := merge_spec v.val at1.val hj (by rw [hs, hq]; exact h3.symm) hwf
      have hres : (index_mut_back (i4, (v.val[i.val]'hiv).2)).val =
          (v.val.eraseIdx (at1.val + 1)).set at1.val
            ((v.val[at1.val]'hat).1, (v.val[at1.val + 1]'hj).2) := by
        have h4 : i4 = (v.val[at1.val]'hat).1 := by
          have := congrArg Prod.fst i4_post1
          simp only at this
          rw [this]; simp [List.getElem_eraseIdx, hi]
        rw [i4_post2, alloc.vec.Vec.set_val_eq, h4]
        simp only [hi]
      have hl : at1.val < ((v.val.eraseIdx (at1.val + 1)).set at1.val
          ((v.val[at1.val]'hat).1, (v.val[at1.val + 1]'hj).2)).length := by
        simp [List.length_eraseIdx, hj]; omega
      refine ⟨by rw [hres]; exact hl, ?_, ?_, ?_, Or.inl ⟨hj, by rw [hq]; exact h3, hres⟩⟩
      · rw [hres]; exact hm.2
      · intro a; rw [hres]; exact (hm.1 a).trans (hc a)
      · simp only [hres, List.getElem_set_self]; exact hs1
    · rw [if_neg h3]
      exact (WP.spec_ok _).mpr ⟨hat, hwf, hc, hs1, Or.inr ⟨fun _ => by rw [hq]; exact h3, rfl⟩⟩
  · refine (WP.spec_ok _).mpr ⟨hat, hwf, hc, hs1, Or.inr ⟨fun hj => ?_, rfl⟩⟩
    simp [alloc.vec.Vec.len] at hlt; omega

#print axioms va_merge_next_spec

end NonosExtraction.IovaHoles
