/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The broker hands out IOVA space only from a hole, and takes it out of
the hole**, on the extracted `take_hole` of
`src/hardware/broker/confine/iova_holes.rs`. `take_hole_spec`: for
well-formed holes, `take_hole` never panics. When it answers an address
`a`, hole `i` is the first that fits, it starts at `a` and ends at some
`e` with `a + length ≤ e`; it is removed when the length fills it, and
otherwise its start moves to `a + length`; the holes stay well formed.
When it answers none, no hole fits and the holes are unchanged.
-/

import NonosExtraction.IovaFirstFitRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

theorem take_hole_spec (holes : alloc.vec.Vec (Std.U64 × Std.U64)) (length : Std.U64)
    (hwf : Wf holes.val) :
    hardware.broker.confine.iova_holes.take_hole holes length ⦃ r =>
      match r.1 with
      | none => r.2 = holes ∧ ∀ k, ¬ fitsAt holes.val length.val k
      | some a => ∃ i e, holes.val[i]? = some (a, e) ∧ 0 < length.val ∧
          a.val + length.val ≤ e.val ∧ (∀ k < i, ¬ fitsAt holes.val length.val k) ∧ Wf r.2.val ∧
          (if a.val + length.val = e.val then r.2.val = holes.val.eraseIdx i
           else ∃ s : Std.U64, s.val = a.val + length.val ∧ r.2.val = holes.val.set i (s, e)) ⦄ := by
  unfold hardware.broker.confine.iova_holes.take_hole
  step with first_fit_spec (hwf := hwf)
  cases o with
  | none =>
    refine (WP.spec_ok _).mpr ⟨rfl, fun k hk => ?_⟩
    by_cases hkl : k < holes.length
    · exact o_post k hkl hk
    · obtain ⟨_, _, hg, _⟩ := hk
      rw [List.getElem?_eq_none (by scalar_tac)] at hg; cases hg
  | some i =>
    obtain ⟨hi, ⟨s0, e0, hget, hpos, hle⟩, hlt⟩ := o_post
    have hil : i.val < holes.val.length := by scalar_tac
    simp only [alloc.vec.Vec.remove, hil, dif_pos]
    step*
    all_goals have hse : (start, end1) = (s0, e0) := by rw [start_post]; exact Option.some_inj.mp (by rw [← List.getElem?_eq_getElem hil]; exact hget)
    all_goals simp only [Prod.mk.injEq] at hse
    all_goals obtain ⟨rfl, rfl⟩ := hse
    · scalar_tac
    · have he : start.val + length.val = end1.val := by
        have := congrArg UScalar.val ‹i1 = length›; omega
      refine ⟨i.val, end1, hget, hpos, hle, hlt, fun h hm => hwf h (List.mem_of_mem_eraseIdx hm), ?_⟩
      rw [if_pos he]
    · scalar_tac
    · have hne : start.val + length.val ≠ end1.val := by
        intro h; apply ‹¬ i1 = length›; scalar_tac
      refine ⟨i.val, end1, hget, hpos, hle, hlt, ?_, ?_⟩
      · intro h hm
        simp only [__post2, alloc.vec.Vec.set_val_eq] at hm
        rcases List.mem_or_eq_of_mem_set hm with hm | hm
        · exact hwf h hm
        · subst hm; scalar_tac
      · rw [if_neg hne]; exact ⟨rest, rest_post, by simp [__post2, alloc.vec.Vec.set_val_eq]⟩

#print axioms take_hole_spec

end NonosExtraction.IovaHoles
