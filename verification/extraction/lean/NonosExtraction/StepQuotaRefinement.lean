/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The quota calls of the step crate (F-6).** `make_steps::pick` reaches
`Quota::room` and `Quota::charge` of src/capabilities/core/quota.rs
through the step crate, whose `Quota` is its own Lean type; `room_spec`
and `charge_spec` restate for it what `CapCoreQuotaRefinement.lean`
proves for the quota crate, with the same list readings `ofL` and
`makerL` and the same premises.
-/

import NonosExtraction.CapCoreQuotaRefinement
import NonosExtraction.ModCapabilitiesCoreStep.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.CapCoreQuota (ofL makerL ofL_eq grow_spec grow_pid_spec)

set_option linter.hashCommand false

namespace NonosExtraction.StepQuota

theorem of_spec (q : capabilities.core.quota.Quota) (pid : Std.U32) :
    ∃ r, q.of pid = ok r ∧ r.val = ofL q.count.val pid.val := by
  unfold capabilities.core.quota.Quota.of
  simp [core.slice.Slice.get, alloc.vec.Vec.deref, core.option.OptionShared0T.copied, ofL]
  refine ⟨_, rfl, ?_⟩
  have hc : (UScalar.cast UScalarTy.Usize pid).val = pid.val := by
    simp
  rw [hc]
  cases h : (↑q.count : List Std.U32)[pid.val]? <;> simp [core.option.Option.unwrap_or]

theorem room_spec (q : capabilities.core.quota.Quota) (pid limit : Std.U32) :
    ∃ b, q.room pid limit = ok b ∧ (b = true ↔ ofL q.count.val pid.val < limit.val) := by
  obtain ⟨r, hr, hv⟩ := of_spec q pid
  unfold capabilities.core.quota.Quota.room
  simp only [hr, bind_tc_ok]
  refine ⟨_, rfl, ?_⟩
  rw [← hv]; simp

theorem none_val : capabilities.core.quota.NONE.val = U32.max := by
  unfold capabilities.core.quota.NONE
  simp [core.num.U32.MAX]
  have : U32.rMax = 4294967295 := rfl
  rw [this]; scalar_tac

theorem makerL_eq (m : List Std.U32) (j : Nat) :
    makerL m j = ((m[j]?).getD capabilities.core.quota.NONE).val := by
  unfold makerL; cases m[j]? <;> simp [none_val]

theorem charge_spec (q : capabilities.core.quota.Quota) (pid : Std.U32) (i : Std.Usize)
    (hi : i.val + 1 ≤ Usize.max) (hp : pid.val + 1 ≤ Usize.max)
    (hc : ofL q.count.val pid.val + 1 ≤ U32.max) :
    q.charge pid i ⦃ q' =>
      (∀ j, makerL q'.maker.val j = if j = i.val then pid.val else makerL q.maker.val j) ∧
      (∀ p, ofL q'.count.val p = if p = pid.val then ofL q.count.val p + 1
        else ofL q.count.val p) ⦄ := by
  unfold capabilities.core.quota.Quota.charge
  dsimp only
  step with grow_spec
  step*
  step with grow_pid_spec
  step*
  case hmax =>
    simp [i4_post] at i5_post1 ⊢
    have h5 : (v1.val)[pid.val]? = some i5 := by rw [i5_post1]; simp
    have e := v1_post2 pid.val
    rw [h5, Option.getD_some] at e
    rw [e, ← ofL_eq]; omega
  have hi4 : i4.val = pid.val := by rw [i4_post]; simp
  refine ⟨fun j => ?_, fun p => ?_⟩
  · rw [__post2, makerL_eq, makerL_eq, ← v_post2 j]
    simp only [alloc.vec.Vec.set_val_eq, List.getElem?_set]
    by_cases hj : j = i.val
    · subst hj; simp [v_post1]
    · simp [hj, Ne.symm hj]
  · rw [i5_post2, ofL_eq, ofL_eq, ← v1_post2 p]
    simp only [alloc.vec.Vec.set_val_eq, List.getElem?_set, hi4]
    by_cases hp' : p = pid.val
    · subst hp'
      simp [i4_post] at i5_post1
      simp [v1_post1, i6_post, i5_post1]
    · simp [hp', Ne.symm hp']

#print axioms room_spec
#print axioms charge_spec

end NonosExtraction.StepQuota
