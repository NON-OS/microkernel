/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`make_steps::pick` hands out a fresh id and charges its maker (F-6).**
`pick_fresh`: from `ObjInv`, the extracted `pick` of
src/capabilities/core/make_steps.rs does not panic, for a pid one below
the top of `usize`. On `Ok id` the quota had room, `id` is `idOf g i`
for a pair not handed out before, `ObjInv` holds with it added, and the
quota records the pid as maker of index `i` with its count one higher.
On an error the quota is unchanged and `ObjInv` holds of the objects.
-/

import NonosExtraction.ObjectsFreshRefinement
import NonosExtraction.StepQuotaRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.CapCoreQuota (ofL makerL)
open NonosExtraction.ObjList (idOf)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem ixV_idOf {id : Std.U64} {g i : Nat} (h : id.val = idOf g i) (hi : i < 65536) :
    (ixV id).val = i := by
  have ha : (id &&& 65535#u64).val = i := by
    rw [UScalar.val_and, h, show (65535#u64).val = 2 ^ 16 - 1 from rfl,
      Nat.and_two_pow_sub_one_eq_mod]
    unfold idOf; omega
  unfold ixV
  rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
    rw [ha]; simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*] <;> omega), ha]

theorem pick_fresh (objects : capabilities.core.objects.Objects) (quota : capabilities.core.quota.Quota)
    (pid : Std.U32) (kind : Std.U8) (limit : Std.U32) (S : Nat → Nat → Prop)
    (I : ObjInv objects S) (hp : pid.val + 1 ≤ Usize.max) :
    capabilities.core.make_steps.pick objects quota pid kind limit ⦃ r =>
      match r.1 with
      | .Ok id => ∃ g i, id.val = idOf g i ∧ i < 65536 ∧ g < 2 ^ 48 ∧ ¬ S g i ∧
          ObjInv r.2.1 (fun g' i' => S g' i' ∨ (g' = g ∧ i' = i)) ∧
          ofL quota.count.val pid.val < limit.val ∧
          (∀ j, makerL r.2.2.maker.val j = if j = i then pid.val else makerL quota.maker.val j) ∧
          (∀ p, ofL r.2.2.count.val p = if p = pid.val then ofL quota.count.val p + 1
            else ofL quota.count.val p)
      | .Err _ => ObjInv r.2.1 S ∧ r.2.2 = quota ⦄ := by
  obtain ⟨b, hb, hbv⟩ := StepQuota.room_spec quota pid limit
  cases b with
  | false =>
    have e : capabilities.core.make_steps.pick objects quota pid kind limit =
        ok (.Err .Quota, objects, quota) := by
      unfold capabilities.core.make_steps.pick; simp [hb]
    rw [e]; exact (WP.spec_ok _).mpr ⟨I, rfl⟩
  | true =>
    have hroom := hbv.mp rfl
    obtain ⟨⟨o, objs1⟩, ht, hpost⟩ := WP.spec_imp_exists (take_fresh objects S kind I)
    cases o with
    | none =>
      have e : capabilities.core.make_steps.pick objects quota pid kind limit =
          ok (.Err .Full, objs1, quota) := by
        unfold capabilities.core.make_steps.pick; simp [hb, ht]
      rw [e]; exact (WP.spec_ok _).mpr ⟨hpost, rfl⟩
    | some id =>
      obtain ⟨g, i, hid, hi, hg, hS, I'⟩ := hpost
      have hix := ixV_idOf hid hi
      have hc : ofL quota.count.val pid.val + 1 ≤ U32.max := by
        have := limit.hBounds; scalar_tac
      obtain ⟨q', hq, hm, hn⟩ := WP.spec_imp_exists (StepQuota.charge_spec quota pid (ixV id)
        (by rw [hix]; scalar_tac) hp hc)
      have e : capabilities.core.make_steps.pick objects quota pid kind limit =
          ok (.Ok id, objs1, q') := by
        unfold capabilities.core.make_steps.pick; simp [hb, ht, ix_spec, hq]
      rw [e]
      refine (WP.spec_ok _).mpr ⟨g, i, hid, hi, hg, hS, I', hroom, fun j => ?_, hn⟩
      rw [hm j, hix]

#print axioms ixV_idOf
#print axioms pick_fresh

end NonosExtraction.CapCoreView
