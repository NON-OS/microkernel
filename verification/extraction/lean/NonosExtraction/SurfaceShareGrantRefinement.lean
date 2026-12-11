/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The share rule for surfaces, on the extracted code of
`src/kernel_core/surface_registry/share/rights_rule.rs`: `grant` records one
receiver of a surface handle.

The theorem (`grant_spec`): naming a receiver the list already holds changes
nothing but the write bit of that entry, which can only be widened; a new receiver
is appended only while the handle has fewer than `MAX_RECEIVERS` (4); else the
list is unchanged. So `grant` never takes a handle past four receivers
(`grant_keeps_cap`), and it does not fail on a list with room for one more
entry.
-/

import NonosExtraction.SurfaceShareGrantLoopRefinement

open Aeneas Aeneas.Std Result
open nonos_m_kernel_core_surface_registry_share_rights_rule

set_option linter.hashCommand false

namespace NonosExtraction.SurfaceShareGrant

theorem no_match {l : List Right} {x : Right} (hs : Found l x l.length none) :
    ∀ j, ¬ MatchAt l x j := by
  intro j hm
  by_cases hj : j < l.length
  · exact hs.1 rfl j hj hm
  · obtain ⟨r, hr, -⟩ := hm
    rw [List.getElem?_eq_none (by omega)] at hr
    cases hr

theorem max_receivers :
    kernel_core.surface_registry.share.rights_rule.MAX_RECEIVERS.val = 4 := by
  simp [kernel_core.surface_registry.share.rights_rule.MAX_RECEIVERS]

/-- Entry `x` changed only in its write bit, widened by `w`. -/
def widen (x : Right) (w : Bool) : Right := { x with write := x.write || w }

/-- **What `grant` does.** Full: the handle already has four receivers and
    this one is not among them; nothing changes. New: it is appended, the
    handle had fewer than four and this receiver was not among them. Already:
    the first entry naming this handle and process has its write widened by
    those of the request, and nothing else changes. -/
theorem grant_spec (rights : alloc.vec.Vec Right) (right : Right)
    (hroom : rights.length < Usize.max) :
    kernel_core.surface_registry.share.rights_rule.grant rights right ⦃ r =>
      (r.1 = .Full ∧ r.2 = rights ∧ (∀ j, ¬ MatchAt rights.val right j) ∧
        4 ≤ hits right.handle rights.val) ∨
      (r.1 = .New ∧ r.2.val = rights.val ++ [right] ∧ (∀ j, ¬ MatchAt rights.val right j) ∧
        hits right.handle rights.val < 4) ∨
      (r.1 = .Already ∧ ∃ i, ∃ hi : i < rights.length, MatchAt rights.val right i ∧
        r.2.val = rights.val.set i (widen rights.val[i] right.write)) ⦄ := by
  unfold kernel_core.surface_registry.share.rights_rule.grant
  step with grant_loop_spec
  split
  · have hno := no_match right1_post3
    have hm := max_receivers
    split
    · rename_i hge
      left
      refine ⟨rfl, rfl, hno, ?_⟩
      have : kernel_core.surface_registry.share.rights_rule.MAX_RECEIVERS.val ≤ receivers.val := hge
      omega
    · step*
  · rename_i _ i
    obtain ⟨hil, hmi, -⟩ := right1_post3.2 i rfl
    step
    split <;> step* <;> (right; right; refine ⟨i.val, hil, hmi, ?_⟩) <;>
      simp_all [widen, alloc.vec.Vec.set]

theorem hits_set (h : Std.U64) (l : List Right) (i : Nat) (hi : i < l.length) (w : Bool) :
    hits h (l.set i (widen l[i] w)) = hits h l := by
  unfold hits
  rw [List.countP_set hi]
  simp only [widen]
  by_cases he : l[i].handle = h
  · have : 0 < l.countP (fun r => decide (r.handle = h)) :=
      List.countP_pos_iff.mpr ⟨l[i], List.getElem_mem hi, by simp [he]⟩
    simp only [he, decide_true, if_true]
    omega
  · simp [he]

theorem hits_append (h : Std.U64) (l : List Right) (x : Right) :
    hits h (l ++ [x]) = hits h l + if x.handle = h then 1 else 0 := by
  unfold hits
  simp [List.countP_append]

/-- **No handle passes four receivers.** If every handle had at most four
    receivers before a grant, every handle has at most four after it. -/
theorem grant_keeps_cap (rights : alloc.vec.Vec Right) (right : Right)
    (hroom : rights.length < Usize.max) (h : Std.U64) (hcap : hits h rights.val ≤ 4) :
    kernel_core.surface_registry.share.rights_rule.grant rights right ⦃ r =>
      hits h r.2.val ≤ 4 ⦄ := by
  apply WP.spec_mono (grant_spec rights right hroom)
  rintro ⟨g, out⟩ (⟨-, rfl, -⟩ | ⟨-, ho, -, hlt⟩ | ⟨-, i, hi, -, ho⟩)
  · exact hcap
  · simp only at ho ⊢
    rw [ho, hits_append]
    split
    · rename_i he; subst he; omega
    · omega
  · simp only at ho ⊢
    rw [ho, hits_set h _ i hi]
    exact hcap

#print axioms grant_spec
#print axioms grant_keeps_cap

end NonosExtraction.SurfaceShareGrant
