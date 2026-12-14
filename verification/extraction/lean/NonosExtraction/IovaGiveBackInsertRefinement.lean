/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Giving back a range below the top frees exactly that range**: the insert
and merge path of `give_back` in `src/hardware/broker/confine/iova_holes.rs`.
`give_back_insert_spec`: for a well formed hole list, a non-empty range
that fits in 64 bits and does not end at `next`, the call returns `next`
unchanged with a well formed list whose free addresses are the old ones
plus exactly `[iova, iova + length)`. Hypotheses: `partition_point` returns
an index at most the length, and the list is shorter than `Usize.max`.
-/

import NonosExtraction.IovaInsertAtRefinement
import NonosExtraction.IovaGiveBackTopRefinement
import NonosExtraction.IovaMergePrevRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem give_back_insert_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (iova length : Std.U64) (i : Std.Usize) (hwf : Wf holes.val) (hpos : 0 < length.val)
    (hfit : iova.val + length.val ≤ U64.max) (hnot : iova.val + length.val ≠ next.val)
    (hpp : core.slice.Slice.partition_point
      hardware.broker.confine.iova_holes.give_back.closure_1.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
      (alloc.vec.Vec.deref holes) iova = ok i)
    (hi : i.val ≤ holes.val.length) (hroom : holes.val.length < Usize.max) :
    hardware.broker.confine.iova_holes.give_back next holes iova length ⦃ r =>
      r.1 = next ∧ Wf r.2.val ∧
        ∀ a, Cov r.2.val a ↔ Cov holes.val a ∨ (iova.val ≤ a ∧ a < iova.val + length.val) ⦄ := by
  obtain ⟨e, hca, he⟩ : ∃ e, iova.checked_add length = some e ∧ e.val = iova.val + length.val := by
    have h1 := U64.checked_add_bv_spec iova length
    revert h1
    cases hc : iova.checked_add length with
    | none => intro h; omega
    | some z => rintro ⟨_, hz, _⟩; exact ⟨z, rfl, hz⟩
  have hne : ¬ e = next := by intro h; apply hnot; rw [← he, h]
  unfold hardware.broker.confine.iova_holes.give_back hardware.broker.confine.iova_space.after_give_back
  have hgt : length > 0#u64 := by scalar_tac
  simp only [lift, hca, core.option.Option.filter, hne, hpp, bind_tc_ok, hgt, decide_true, if_true,
    if_false, bne_self_eq_false, Bool.false_eq_true,
    hardware.broker.confine.iova_holes.give_back.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once]
  step with IovaInsertAt.insert_at_spec
  step
  simp only [core.slice.Slice.get, alloc.vec.Vec.deref,
    core.option.Option.is_some_and, bind_tc_ok]
  have hlen1 : holes1.val.length = holes.val.length + 1 := by
    rw [holes1_post, List.length_insertIdx]; simp; omega
  have hx : (holes1.val[i.val]'(by omega)) = (iova, e) := by
    simp only [holes1_post]; exact List.getElem_insertIdx_self _
  simp only [Aeneas.Std.Slice.getElem?_Usize_eq, i1_post]
  have hie : iova.val ≤ e.val := by omega
  have hW1 : Wf holes1.val := by rw [holes1_post]; exact wf_insertIdx _ _ _ hi hwf hie
  have hC1 : ∀ a, Cov holes1.val a ↔ Cov holes.val a ∨ (iova.val ≤ a ∧ a < iova.val + length.val) := by
    intro a; rw [holes1_post, cov_insertIdx _ _ _ hi, he]
  have hi1 : i.val < holes1.val.length := by omega
  have hs1 : (holes1.val[i.val]'hi1).1 = iova := by rw [hx]
  have fin := merge_prev_spec next iova i
  rcases hopt : holes1.val[i.val + 1]? with _ | ⟨s', e'⟩
  · simp only [bind_tc_ok, Bool.false_eq_true, if_false]
    exact WP.spec_mono (fin holes1 _ hW1 hC1 hi1 hs1) fun _ h => ⟨h.1, h.2.1, h.2.2.1⟩
  · simp only [hardware.broker.confine.iova_holes.give_back.closure_2.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once]
    change (do let b ← ok (decide (s' = e)); _) ⦃ _ ⦄
    simp only [bind_tc_ok]
    by_cases hse : s' = e
    · simp only [hse, decide_true, if_true]
      have hj : i.val + 1 < holes1.val.length := by
        rcases List.getElem?_eq_some_iff.mp hopt with ⟨h, _⟩; exact h
      have hq : holes1.val[i.val + 1]'hj = (e, e') := by
        rcases List.getElem?_eq_some_iff.mp hopt with ⟨_, h⟩; rw [h, hse]
      have hm := merge_spec holes1.val i.val hj (by rw [hx, hq]) hW1
      refine WP.spec_bind (Pₘ := fun h2 : alloc.vec.Vec (Std.U64 × Std.U64) =>
        ∃ hi2 : i.val < h2.val.length, Wf h2.val ∧
          (∀ a, Cov h2.val a ↔ Cov holes.val a ∨ (iova.val ≤ a ∧ a < iova.val + length.val)) ∧
          (h2.val[i.val]'hi2).1 = iova) ?_ ?_
      · have hi1' : i1.val < holes1.val.length := by omega
        simp only [alloc.vec.Vec.remove, dif_pos hi1', bind_tc_ok]
        change (do
          let ((i3, _), index_mut_back) ← alloc.vec.Vec.index_mut_usize
            (⟨holes1.val.eraseIdx i1.val, _⟩ : alloc.vec.Vec (Std.U64 × Std.U64)) i
          ok (index_mut_back (i3, (holes1.val[i1.val]'hi1').2))) ⦃ _ ⦄
        have hb : i.val < (holes1.val.eraseIdx i1.val).length := by
          simp [List.length_eraseIdx, hi1']; omega
        step
        have hres : (index_mut_back (i3, (holes1.val[i1.val]'hi1').2)).val =
            (holes1.val.eraseIdx (i.val + 1)).set i.val
              ((holes1.val[i.val]'hi1).1, (holes1.val[i.val + 1]'hj).2) := by
          have h3 : i3 = (holes1.val[i.val]'hi1).1 := by
            have := congrArg Prod.fst i3_post1
            simp only at this
            rw [this]; simp [List.getElem_eraseIdx, i1_post]
          rw [i3_post2, alloc.vec.Vec.set_val_eq, h3]
          simp only [i1_post]
        have hl : i.val < ((holes1.val.eraseIdx (i.val + 1)).set i.val
            ((holes1.val[i.val]'hi1).1, (holes1.val[i.val + 1]'hj).2)).length := by
          simp [List.length_eraseIdx, hj]; omega
        refine ⟨by rw [hres]; exact hl, ?_, ?_, ?_⟩
        · rw [hres]; exact hm.2
        · intro a; rw [hres]; exact (hm.1 a).trans (hC1 a)
        · simp only [hres, List.getElem_set_self]; exact hs1
      · rintro h2 ⟨hi2, hW2, hC2, hs2⟩
        exact WP.spec_mono (fin h2 _ hW2 hC2 hi2 hs2) fun _ h => ⟨h.1, h.2.1, h.2.2.1⟩
    · simp only [hse, decide_false, Bool.false_eq_true, if_false]
      exact WP.spec_mono (fin holes1 _ hW1 hC1 hi1 hs1) fun _ h => ⟨h.1, h.2.1, h.2.2.1⟩

#print axioms give_back_insert_spec

end NonosExtraction.IovaHoles
