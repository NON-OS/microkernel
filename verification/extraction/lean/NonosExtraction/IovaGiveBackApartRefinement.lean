/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Giving back keeps the holes apart and below the pointer**, on the
extracted `give_back` of `src/hardware/broker/confine/iova_holes.rs`.
`give_back_loop_apart_spec`: for holes that are apart and end at or below
the pointer, the loop that lowers it returns a pointer no higher, with
holes that are apart and end below it. `give_back_apart_spec`: for holes
that are apart and end below `next`, and a range that ends at or below
`next` and holds no hole address, every path of the call returns a
pointer at or below `next` with holes that are apart and end below it.
Hypotheses: `partition_point` returns an index at most the length, every
hole before it starting below `iova` and every hole from it on at or
above, and the list is shorter than `Usize.max`.
-/

import NonosExtraction.IovaGiveBackTopRefinement
import NonosExtraction.IovaGiveBackInsertApartRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem give_back_loop_apart_spec (n0 : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (hA : Apart holes.val) (hb : ∀ h ∈ holes.val, h.2.val ≤ n0.val) :
    hardware.broker.confine.iova_holes.give_back_loop n0 holes ⦃ r =>
      r.1.val ≤ n0.val ∧ Apart r.2.val ∧ ∀ h ∈ r.2.val, h.2.val < r.1.val ⦄ := by
  unfold hardware.broker.confine.iova_holes.give_back_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.U64 × alloc.vec.Vec (Std.U64 × Std.U64)) => st.2.val.length)
    (inv := fun (st : Std.U64 × alloc.vec.Vec (Std.U64 × Std.U64)) =>
      st.1.val ≤ n0.val ∧ Apart st.2.val ∧ ∀ h ∈ st.2.val, h.2.val ≤ st.1.val)
  · rintro ⟨n, h⟩ ⟨hn, hp, hc⟩
    simp only at hn hp hc
    dsimp only
    have ht := apart_top h.val n hp hc
    cases hg : h.val.getLast? with
    | none =>
      have e : hardware.broker.confine.iova_holes.give_back_loop.body n h = ok (.done (n, h)) := by
        unfold hardware.broker.confine.iova_holes.give_back_loop.body
        simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg]
      rw [e]
      exact (WP.spec_ok _).mpr ⟨hn, hp, fun x hx => by simp [List.getLast?_eq_none_iff.1 hg] at hx⟩
    | some p =>
      obtain ⟨s, top⟩ := p
      by_cases htn : top = n
      · subst htn
        have e : hardware.broker.confine.iova_holes.give_back_loop.body top h =
            ok (.cont (s, ⟨h.val.dropLast, by have := h.property; simp only [List.length_dropLast]; omega⟩)) := by
          unfold hardware.broker.confine.iova_holes.give_back_loop.body
          simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, alloc.vec.Vec.pop]
        rw [e]
        obtain ⟨h1, h2⟩ := ht.1 s hg
        have hst : s.val ≤ top.val := Nat.le_of_lt (hp.1 (s, top) (List.mem_of_getLast? hg))
        refine (WP.spec_ok _).mpr ⟨⟨by dsimp only; omega, h1, fun x hx => Nat.le_of_lt (h2 x hx)⟩, ?_⟩
        have : h.val ≠ [] := by intro he; simp [he] at hg
        simp only [List.length_dropLast]
        have := List.length_pos_of_ne_nil this
        omega
      · have e : hardware.broker.confine.iova_holes.give_back_loop.body n h = ok (.done (n, h)) := by
          unfold hardware.broker.confine.iova_holes.give_back_loop.body
          have hv : top.val ≠ n.val := fun hv => htn (UScalar.eq_of_val_eq hv)
          simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, hv]
        rw [e]
        refine (WP.spec_ok _).mpr ⟨hn, hp, ht.2 fun q hq => ?_⟩
        rw [hg] at hq; cases hq; exact htn
  · exact ⟨le_refl _, hA, hb⟩

theorem give_back_apart_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (iova length : Std.U64) (hA : Apart holes.val) (hbelow : ∀ h ∈ holes.val, h.2.val < next.val)
    (hin : iova.val + length.val ≤ next.val)
    (hfree : ∀ a, iova.val ≤ a → a < iova.val + length.val → ¬ Cov holes.val a)
    (hroom : holes.val.length < Usize.max)
    (hpp : ∃ i, core.slice.Slice.partition_point
      hardware.broker.confine.iova_holes.give_back.closure_1.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
      (alloc.vec.Vec.deref holes) iova = ok i ∧ i.val ≤ holes.val.length ∧
      (∀ x ∈ holes.val.take i.val, x.1.val < iova.val) ∧
      (∀ y ∈ holes.val.drop i.val, iova.val ≤ y.1.val)) :
    hardware.broker.confine.iova_holes.give_back next holes iova length ⦃ r =>
      r.1.val ≤ next.val ∧ Apart r.2.val ∧ ∀ h ∈ r.2.val, h.2.val < r.1.val ⦄ := by
  rcases Nat.eq_zero_or_pos length.val with h0 | hpos
  · apply WP.spec_mono (give_back_skip_spec next holes iova length (Or.inl h0))
    rintro r rfl; exact ⟨le_refl _, hA, hbelow⟩
  rcases Nat.lt_or_eq_of_le hin with hlt | heq
  · obtain ⟨i, hpp, hi, hpa, hpb⟩ := hpp
    apply WP.spec_mono (give_back_insert_apart_spec next holes iova length i hA hbelow hpos hlt
      hfree hpp hi hroom hpa hpb)
    rintro r ⟨h1, h2, h3⟩; rw [h1]; exact ⟨le_refl _, h2, h3⟩
  have hca : iova.checked_add length = some next := by
    have h1 := U64.checked_add_bv_spec iova length
    revert h1
    cases hc : iova.checked_add length with
    | none => intro h; have : next.val ≤ U64.max := by scalar_tac
              omega
    | some z => rintro ⟨_, hz, _⟩; exact congrArg some (UScalar.eq_of_val_eq (by omega))
  have hne : ¬ iova.val = next.val := by omega
  have e : hardware.broker.confine.iova_holes.give_back next holes iova length =
      hardware.broker.confine.iova_holes.give_back_loop iova holes := by
    unfold hardware.broker.confine.iova_holes.give_back hardware.broker.confine.iova_space.after_give_back
    simp [lift, hca, core.option.Option.filter, hne, hpos,
      hardware.broker.confine.iova_holes.give_back.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once]
  have hle : ∀ h ∈ holes.val, h.2.val ≤ iova.val := by
    intro h hh
    by_contra hc
    have := hA.1 h hh; have := hbelow h hh
    exact hfree (max h.1.val iova.val) (by omega) (by omega) ⟨h, hh, by omega, by omega⟩
  rw [e]
  apply WP.spec_mono (give_back_loop_apart_spec iova holes hA hle)
  rintro r ⟨h1, h2, h3⟩; exact ⟨by omega, h2, h3⟩

#print axioms give_back_loop_apart_spec
#print axioms give_back_apart_spec

end NonosExtraction.IovaHoles
