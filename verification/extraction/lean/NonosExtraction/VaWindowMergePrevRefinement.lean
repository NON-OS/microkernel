/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Merging a freed range into the range below it keeps the free set**: the
second merge block of `VaWindow::release` in
`src/hardware/broker/va_window.rs`. `va_merge_prev_spec`: when the range
at index `at` starts at `start` and the list is well formed, the block
returns a well formed list that frees exactly the same addresses, whether
or not the range below ends at `start`; it is the list with the range at
`at` merged into the one below when it does, and the list unchanged when
it does not.
-/

import NonosExtraction.IovaMergeListRefinement
import NonosExtraction.ModHardwareBrokerVaWindow.Funs
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem va_merge_prev_spec (v : alloc.vec.Vec (Std.U64 × Std.U64)) (at1 : Std.Usize)
    (start : Std.U64) (P : Nat → Prop) (hwf : Wf v.val) (hc : ∀ a, Cov v.val a ↔ P a)
    (hi : at1.val < v.val.length) (hs : (v.val[at1.val]'hi).1 = start) :
    (if at1 > 0#usize then do
        let i2 ← at1 - 1#usize
        let (_, i3) ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (Std.U64 ×
          Std.U64)) v i2
        if i3 = start then do
            let ((_, i4), v3) ← alloc.vec.Vec.remove Global v at1
            let ((i5, _), index_mut_back) ←
              alloc.vec.Vec.index_mut (core.slice.index.SliceIndexUsizeSlice
                (Std.U64 × Std.U64)) v3 i2
            ok (index_mut_back (i5, i4))
          else ok v
      else ok v) ⦃ v2 => Wf v2.val ∧ (∀ a, Cov v2.val a ↔ P a) ∧
        ((∃ j, ∃ hj : j + 1 < v.val.length, at1.val = j + 1 ∧ (v.val[j]'(by omega)).2 = start ∧
            v2.val = (v.val.eraseIdx (j + 1)).set j ((v.val[j]'(by omega)).1, (v.val[j + 1]'hj).2)) ∨
          ((∀ j (hj : j + 1 < v.val.length), at1.val = j + 1 → (v.val[j]'(by omega)).2 ≠ start) ∧
            v2 = v)) ⦄ := by
  split_ifs with hp
  · have hi0 : 0 < at1.val := by scalar_tac
    obtain ⟨j, hj1⟩ : ∃ j, at1.val = j + 1 := ⟨at1.val - 1, by omega⟩
    have hj : j + 1 < v.val.length := by omega
    have hs' : (v.val[j + 1]'hj).1 = start := by simp only [← hj1]; exact hs
    step
    have hij : i2.val = j := by omega
    rcases hq : (v.val[j]'(by omega)) with ⟨p1, p2⟩
    have e1 : alloc.vec.Vec.index_usize v i2 = ok (p1, p2) := by
      simp [alloc.vec.Vec.index_usize, hij, show j < v.val.length by omega, hq]
    rw [e1]
    simp only [bind_tc_ok]
    change (if p2 = start then _ else ok v) ⦃ _ ⦄
    by_cases h3 : p2 = start
    · rw [if_pos h3]
      simp only [alloc.vec.Vec.remove, dif_pos hi, bind_tc_ok]
      change (do
        let ((i5, _), index_mut_back) ← alloc.vec.Vec.index_mut_usize
          (⟨v.val.eraseIdx at1.val, _⟩ : alloc.vec.Vec (Std.U64 × Std.U64)) i2
        ok (index_mut_back (i5, (v.val[at1.val]'hi).2))) ⦃ _ ⦄
      have hb3 : i2.val < (v.val.eraseIdx at1.val).length := by
        simp [List.length_eraseIdx, hi]; omega
      step
      have hm := merge_spec v.val j hj (by rw [hq, hs']; exact h3) hwf
      have hres : (index_mut_back (i5, (v.val[at1.val]'hi).2)).val =
          (v.val.eraseIdx (j + 1)).set j ((v.val[j]'(by omega)).1, (v.val[j + 1]'hj).2) := by
        have h5 : i5 = (v.val[j]'(by omega)).1 := by
          have := congrArg Prod.fst i5_post1
          simp only at this
          rw [this]; simp [List.getElem_eraseIdx, hij, hj1]
        rw [i5_post2, alloc.vec.Vec.set_val_eq, h5]
        simp only [hij, hj1]
      exact ⟨by rw [hres]; exact hm.2, fun a => by rw [hres]; exact (hm.1 a).trans (hc a),
        Or.inl ⟨j, hj, hj1, by rw [hq]; exact h3, hres⟩⟩
    · rw [if_neg h3]
      refine (WP.spec_ok _).mpr ⟨hwf, hc, Or.inr ⟨fun j' hj' hj1' => ?_, rfl⟩⟩
      obtain rfl : j' = j := by omega
      rw [hq]; exact h3
  · refine (WP.spec_ok _).mpr ⟨hwf, hc, Or.inr ⟨fun j hj h => ?_, rfl⟩⟩
    have : at1.val = 0 := by scalar_tac
    omega

#print axioms va_merge_prev_spec

end NonosExtraction.IovaHoles
