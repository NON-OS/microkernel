/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Releasing a reserved range keeps the window sorted and apart**, on the
extracted `VaWindow::release` of `src/hardware/broker/va_window.rs`.
`release_apart_spec`: when the free ranges are apart and end below `top`,
and the range released is nonempty, ends at or below `top` and holds no
free address, the free ranges afterwards are apart and end below `top`.
Hypotheses: `partition_point` returns an index at most the length with
every range before it starting below the start of the range and every
range from it on at or above, and the list is shorter than `Usize.max`.
-/

import NonosExtraction.VaWindowReleaseRefinement
import NonosExtraction.RunApartPlaceRefinement
import NonosExtraction.RunApartShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem release_apart_spec (w : hardware.broker.va_window.VaWindow) (start bytes : Std.U64)
    (at1 : Std.Usize) (hA : Apart w.free.val) (hbelow : ∀ h ∈ w.free.val, h.2.val < w.top.val)
    (hpos : 0 < bytes.val) (hin : start.val + bytes.val ≤ w.top.val)
    (hfree : ∀ a, start.val ≤ a → a < start.val + bytes.val → ¬ Cov w.free.val a)
    (hpp : core.slice.Slice.partition_point
      hardware.broker.va_window.VaWindow.release.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
      (alloc.vec.Vec.deref w.free) start = ok at1)
    (hat : at1.val ≤ w.free.val.length) (hroom : w.free.val.length < Usize.max)
    (hpa : ∀ x ∈ w.free.val.take at1.val, x.1.val < start.val)
    (hpb : ∀ y ∈ w.free.val.drop at1.val, start.val ≤ y.1.val) :
    w.release start bytes ⦃ r => Apart r.free.val ∧ ∀ h ∈ r.free.val, h.2.val < r.top.val ⦄ := by
  have hwf : Wf w.free.val := fun h hh => Nat.le_of_lt (hA.1 h hh)
  unfold hardware.broker.va_window.VaWindow.release
  step
  simp only [hpp, bind_tc_ok]
  step with VaWindowInsertAt.insert_at_spec
  step
  have hAlen : (w.free.val.take at1.val).length = at1.val := by simp [List.length_take]; omega
  have hv : v.val = w.free.val.take at1.val ++ (start, end1) :: w.free.val.drop at1.val := by
    rw [v_post, insertIdx_split _ _ _ hat]
  have hlen : v.val.length = w.free.val.length + 1 := by
    rw [v_post, List.length_insertIdx]; simp; omega
  have hat1 : at1.val < v.val.length := by omega
  have hx : v.val[at1.val]'hat1 = (start, end1) := by
    simp only [v_post]; exact List.getElem_insertIdx_self _
  have hW : Wf v.val := by rw [v_post]; exact wf_insertIdx _ _ _ hat hwf (by scalar_tac)
  have hC : ∀ a, Cov v.val a ↔ Cov w.free.val a ∨ (start.val ≤ a ∧ a < start.val + bytes.val) := by
    intro a; rw [v_post, cov_insertIdx _ _ _ hat, end1_post]
  refine WP.spec_bind (va_merge_next_spec v at1 i start end1 _ hW hC hat1 hx i_post) ?_
  rintro v1 ⟨h1, hW1, hC1, hs1, hsh1⟩
  obtain ⟨B0, hi, hv1, hright⟩ := next_shape _ _ v.val v1.val at1.val start end1 hAlen hv hat1
    (hsh1.imp_right fun h => ⟨h.1, congrArg Subtype.val h.2⟩)
  refine WP.spec_bind (va_merge_prev_spec v1 at1 start _ hW1 hC1 h1 hs1) ?_
  rintro v2 ⟨-, -, hsh2⟩
  obtain ⟨A0, lo, hv2, hleft⟩ := prev_shape _ _ v1.val v2.val at1.val start hi hAlen hv1
    (hsh2.imp_right fun h => ⟨h.1, congrArg Subtype.val h.2⟩)
  have hApF : Apart v2.val := by
    rw [hv2]
    exact apart_place w.free.val at1.val start end1 hA (by scalar_tac) hpa hpb
      (by rw [end1_post]; exact hfree) A0 B0 lo hi hleft hright
  have hbF : ∀ h ∈ v2.val, h.2.val ≤ w.top.val := by
    rw [hv2]
    refine place_below w.free.val at1.val end1 w.top.val (fun h hh => Nat.le_of_lt (hbelow h hh))
      (by scalar_tac) A0 B0 lo hi ?_ ?_
    · rcases hleft with ⟨h, -⟩ | ⟨p, h, -⟩
      · exact Or.inl h
      · exact Or.inr ⟨p, h⟩
    · rcases hright with ⟨h, h', -⟩ | ⟨n, h, -, h'⟩
      · exact Or.inl ⟨h, h'⟩
      · exact Or.inr ⟨n, h, h'⟩
  have htop := apart_top v2.val w.top hApF hbF
  cases hg : v2.val.getLast? with
  | none =>
    simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and]
    exact ⟨hApF, fun a b hm => htop.2 (by simp [hg]) (a, b) hm⟩
  | some p =>
    obtain ⟨s, e⟩ := p
    by_cases het : e = w.top
    · subst het
      simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and,
        alloc.vec.Vec.pop, core.option.Option.map_or,
        hardware.broker.va_window.VaWindow.release.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once,
        hardware.broker.va_window.VaWindow.release.closure_2.Insts.CoreOpsFunctionFnOnceTuplePairU64U64U64.call_once]
      exact ⟨(htop.1 s hg).1, fun a b hm => (htop.1 s hg).2 (a, b) hm⟩
    · have hv : e.val ≠ w.top.val := fun hv => het (UScalar.eq_of_val_eq hv)
      simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and,
        hardware.broker.va_window.VaWindow.release.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once, hv]
      refine ⟨hApF, fun a b hm => htop.2 (fun p hp => ?_) (a, b) hm⟩
      rw [hg] at hp; cases hp; exact het

#print axioms release_apart_spec

end NonosExtraction.IovaHoles
