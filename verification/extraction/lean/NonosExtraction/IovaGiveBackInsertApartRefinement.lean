/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Giving back a range below the pointer keeps the holes apart**, on the
insert and merge path of `give_back` in
`src/hardware/broker/confine/iova_holes.rs`.
`give_back_insert_apart_spec`: for holes that are apart and end below
`next`, a nonempty range that ends below `next` and holds no hole
address, the call returns `next` with holes that are apart and end below
`next`. Hypotheses: `partition_point` returns an index at most the
length, every hole before it starting below `iova` and every hole from it
on at or above, and the list is shorter than `Usize.max`.
-/

import NonosExtraction.IovaInsertAtRefinement
import NonosExtraction.IovaPrevApartRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem give_back_insert_apart_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (iova length : Std.U64) (i : Std.Usize) (hA : Apart holes.val)
    (hbelow : ∀ h ∈ holes.val, h.2.val < next.val) (hpos : 0 < length.val)
    (hin : iova.val + length.val < next.val)
    (hfree : ∀ a, iova.val ≤ a → a < iova.val + length.val → ¬ Cov holes.val a)
    (hpp : core.slice.Slice.partition_point
      hardware.broker.confine.iova_holes.give_back.closure_1.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
      (alloc.vec.Vec.deref holes) iova = ok i)
    (hi : i.val ≤ holes.val.length) (hroom : holes.val.length < Usize.max)
    (hpa : ∀ x ∈ holes.val.take i.val, x.1.val < iova.val)
    (hpb : ∀ y ∈ holes.val.drop i.val, iova.val ≤ y.1.val) :
    hardware.broker.confine.iova_holes.give_back next holes iova length ⦃ r =>
      r.1 = next ∧ Apart r.2.val ∧ ∀ h ∈ r.2.val, h.2.val < next.val ⦄ := by
  have hfit : iova.val + length.val ≤ U64.max := by scalar_tac
  obtain ⟨e, hca, he⟩ : ∃ e, iova.checked_add length = some e ∧ e.val = iova.val + length.val := by
    have h1 := U64.checked_add_bv_spec iova length
    revert h1
    cases hc : iova.checked_add length with
    | none => intro h; omega
    | some z => rintro ⟨_, hz, _⟩; exact ⟨z, rfl, hz⟩
  have hne : ¬ e = next := by intro h; rw [h] at he; omega
  unfold hardware.broker.confine.iova_holes.give_back hardware.broker.confine.iova_space.after_give_back
  have hgt : length > 0#u64 := by scalar_tac
  simp only [lift, hca, core.option.Option.filter, hne, hpp, bind_tc_ok, hgt, decide_true, if_true,
    if_false, bne_self_eq_false, Bool.false_eq_true,
    hardware.broker.confine.iova_holes.give_back.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once]
  step with IovaInsertAt.insert_at_spec
  step
  simp only [core.slice.Slice.get, alloc.vec.Vec.deref, core.option.Option.is_some_and, bind_tc_ok]
  simp only [Aeneas.Std.Slice.getElem?_Usize_eq, i1_post]
  have hAlen : (holes.val.take i.val).length = i.val := by simp [List.length_take]; omega
  have hv1 : holes1.val = holes.val.take i.val ++ (iova, e) :: holes.val.drop i.val := by
    rw [holes1_post, insertIdx_split _ _ _ hi]
  have hie : iova.val < e.val := by omega
  have hen : e.val < next.val := by omega
  have hfr : ∀ a, iova.val ≤ a → a < e.val → ¬ Cov holes.val a := by rw [he]; exact hfree
  have hnth : ∀ n B', holes.val.drop i.val = n :: B' → holes1.val[i.val + 1]? = some n := by
    intro n B' hB
    rw [hv1, hB, List.getElem?_append_right (by omega)]; simp [hAlen]
  have fin := prev_apart next iova e i
  rcases hopt : holes1.val[i.val + 1]? with _ | ⟨s', e'⟩
  · simp only [bind_tc_ok, Bool.false_eq_true, if_false]
    refine fin holes1 holes.val _ e hA hbelow hie hen hfr hpa hpb hAlen hv1
      (Or.inl ⟨rfl, rfl, fun n hn => ?_⟩)
    obtain ⟨B', hB⟩ := List.head?_eq_some_iff.1 hn
    rw [hnth n B' hB] at hopt; cases hopt
  · simp only [hardware.broker.confine.iova_holes.give_back.closure_2.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once]
    change (do let b ← ok (decide (s' = e)); _) ⦃ _ ⦄
    simp only [bind_tc_ok]
    by_cases hse : s' = e
    · simp only [hse, decide_true, if_true]
      have hj : i.val + 1 < holes1.val.length := by
        rcases List.getElem?_eq_some_iff.mp hopt with ⟨h, _⟩; exact h
      have hq : holes1.val[i.val + 1]'hj = (e, e') := by
        rcases List.getElem?_eq_some_iff.mp hopt with ⟨_, h⟩; rw [h, hse]
      have hi1 : i.val < holes1.val.length := by omega
      refine WP.spec_bind (Pₘ := fun h2 : alloc.vec.Vec (Std.U64 × Std.U64) =>
        h2.val = (holes1.val.eraseIdx (i.val + 1)).set i.val
          ((holes1.val[i.val]'hi1).1, (holes1.val[i.val + 1]'hj).2)) ?_ ?_
      · have hi1' : i1.val < holes1.val.length := by omega
        simp only [alloc.vec.Vec.remove, dif_pos hi1', bind_tc_ok]
        change (do
          let ((i3, _), index_mut_back) ← alloc.vec.Vec.index_mut_usize
            (⟨holes1.val.eraseIdx i1.val, _⟩ : alloc.vec.Vec (Std.U64 × Std.U64)) i
          ok (index_mut_back (i3, (holes1.val[i1.val]'hi1').2))) ⦃ _ ⦄
        have hb : i.val < (holes1.val.eraseIdx i1.val).length := by
          simp [List.length_eraseIdx, hi1']; omega
        step
        have h3 : i3 = (holes1.val[i.val]'hi1).1 := by
          have := congrArg Prod.fst i3_post1
          simp only at this
          rw [this]; simp [List.getElem_eraseIdx, i1_post]
        rw [i3_post2, alloc.vec.Vec.set_val_eq, h3]
        simp only [i1_post]
      · intro h2 hv2
        obtain ⟨B0, hi2, hv2', hright⟩ := next_shape _ _ holes1.val h2.val i.val iova e hAlen hv1 hi1
          (Or.inl ⟨hj, by rw [hq], hv2⟩)
        exact fin h2 holes.val B0 hi2 hA hbelow hie hen hfr hpa hpb hAlen hv2' hright
    · simp only [hse, decide_false, Bool.false_eq_true, if_false]
      refine fin holes1 holes.val _ e hA hbelow hie hen hfr hpa hpb hAlen hv1
        (Or.inl ⟨rfl, rfl, fun n hn => ?_⟩)
      obtain ⟨B', hB⟩ := List.head?_eq_some_iff.1 hn
      rw [hnth n B' hB] at hopt
      cases hopt; exact hse

#print axioms give_back_insert_apart_spec

end NonosExtraction.IovaHoles
