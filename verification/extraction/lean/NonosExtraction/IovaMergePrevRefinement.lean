/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Merging a freed range into the range below it keeps the free set**: the
second merge block of `give_back` in `src/hardware/broker/confine/iova_holes.rs`.
`merge_prev_spec`: when the range at index `i` starts at `iova` and the
list is well formed, the block returns `next` with a well formed list that
frees exactly the same addresses, whether or not the range below ends at
`iova`; it is the list with the range at `i` merged into the one below
when it does, and the list unchanged when it does not.
-/

import NonosExtraction.IovaMergeListRefinement
import NonosExtraction.ModHardwareBrokerConfineIovaHoles.Funs
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem merge_prev_spec (next iova : Std.U64) (i : Std.Usize) (h2 : alloc.vec.Vec (Std.U64 × Std.U64))
    (P : Nat → Prop) (hwf : Wf h2.val) (hc : ∀ a, Cov h2.val a ↔ P a)
    (hi : i.val < h2.val.length) (hs : (h2.val[i.val]'hi).1 = iova) :
    (if i > 0#usize then do
        let i2 ← i - 1#usize
        let (_, i3) ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (Std.U64 × Std.U64)) h2 i2
        if i3 = iova then do
            let ((_, i4), holes3) ← alloc.vec.Vec.remove Global h2 i
            let ((i5, _), index_mut_back) ←
              alloc.vec.Vec.index_mut (core.slice.index.SliceIndexUsizeSlice (Std.U64 × Std.U64)) holes3 i2
            ok (next, index_mut_back (i5, i4))
          else ok (next, h2)
      else ok (next, h2)) ⦃ r => r.1 = next ∧ Wf r.2.val ∧ (∀ a, Cov r.2.val a ↔ P a) ∧
        ((∃ j, ∃ hj : j + 1 < h2.val.length, i.val = j + 1 ∧ (h2.val[j]'(by omega)).2 = iova ∧
            r.2.val = (h2.val.eraseIdx (j + 1)).set j ((h2.val[j]'(by omega)).1, (h2.val[j + 1]'hj).2)) ∨
          ((∀ j (hj : j + 1 < h2.val.length), i.val = j + 1 → (h2.val[j]'(by omega)).2 ≠ iova) ∧
            r.2 = h2)) ⦄ := by
  split_ifs with hp
  · have hi0 : 0 < i.val := by scalar_tac
    obtain ⟨j, hj1⟩ : ∃ j, i.val = j + 1 := ⟨i.val - 1, by omega⟩
    have hj : j + 1 < h2.val.length := by omega
    have hs' : (h2.val[j + 1]'hj).1 = iova := by simp only [← hj1]; exact hs
    step
    have hb : i2.val < h2.val.length := by scalar_tac
    have hij : i2.val = j := by omega
    rcases hq : (h2.val[j]'(by omega)) with ⟨p1, p2⟩
    have e1 : alloc.vec.Vec.index_usize h2 i2 = ok (p1, p2) := by
      simp [alloc.vec.Vec.index_usize, hij, show j < h2.val.length by omega, hq]
    rw [e1]
    simp only [bind_tc_ok]
    change (if p2 = iova then _ else ok (next, h2)) ⦃ _ ⦄
    by_cases h3 : p2 = iova
    · rw [if_pos h3]
      simp only [alloc.vec.Vec.remove, dif_pos hi, bind_tc_ok]
      change (do
        let ((i5, _), index_mut_back) ← alloc.vec.Vec.index_mut_usize
          (⟨h2.val.eraseIdx i.val, _⟩ : alloc.vec.Vec (Std.U64 × Std.U64)) i2
        ok (next, index_mut_back (i5, (h2.val[i.val]'hi).2))) ⦃ _ ⦄
      have hb3 : i2.val < (h2.val.eraseIdx i.val).length := by simp [List.length_eraseIdx, hi]; omega
      step
      have hm := merge_spec h2.val j hj (by rw [hq, hs']; exact h3) hwf
      have hres : (index_mut_back (i5, (h2.val[i.val]'hi).2)).val =
          (h2.val.eraseIdx (j + 1)).set j ((h2.val[j]'(by omega)).1, (h2.val[j + 1]'hj).2) := by
        have hij2 : i2.val = j := by omega
        have h5 : i5 = (h2.val[j]'(by omega)).1 := by
          have := congrArg Prod.fst i5_post1
          simp only at this
          rw [this]; simp [List.getElem_eraseIdx, hij2, hj1]
        rw [i5_post2, alloc.vec.Vec.set_val_eq, h5]
        simp only [hij2, hj1]
      refine ⟨?_, ?_, Or.inl ⟨j, hj, hj1, by rw [hq]; exact h3, hres⟩⟩
      · rw [hres]; exact hm.2
      · intro a; rw [hres]; exact (hm.1 a).trans (hc a)
    · rw [if_neg h3]
      refine (WP.spec_ok _).mpr ⟨rfl, hwf, hc, Or.inr ⟨fun j' hj' hj1' => ?_, rfl⟩⟩
      obtain rfl : j' = j := by omega
      rw [hq]; exact h3
  · refine (WP.spec_ok _).mpr ⟨rfl, hwf, hc, Or.inr ⟨fun j hj h => ?_, rfl⟩⟩
    have : i.val = 0 := by scalar_tac
    omega

#print axioms merge_prev_spec

end NonosExtraction.IovaHoles
