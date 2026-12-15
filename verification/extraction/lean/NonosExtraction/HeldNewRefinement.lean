/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The premises of `make` hold from the start** (F-6), on the extracted code
of `src/capabilities/core/life.rs`. `own_groups_spec`: the space of `pids`
fresh threads puts thread `p` in group `p`. `new_ready`: `Held::new`
returns, and its state meets `MakeReady` in the boot state of the
specification for the pairs `Preset`, generation 0 at every preset index.
-/
import NonosExtraction.HeldReadyCloseRefinement
open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

/-- **`own_groups_spec`.** `own_groups pids` returns `pids` slots, slot `k`
holding `k`, whenever `pids` fits in a `u32`. -/
theorem own_groups_spec (pids : Std.Usize) (hp : pids.val ≤ U32.max) :
    capabilities.core.ipc.fresh.own_groups pids ⦃ v =>
      v.length = pids.val ∧ ∀ k < pids.val, (v.val[k]?).map (·.val) = some k ⦄ := by
  unfold capabilities.core.ipc.fresh.own_groups
  have hc : (UScalar.cast .U32 pids).val = pids.val := by
    simp only [UScalar.cast_val_eq, UScalarTy.U32_numBits_eq]
    exact Nat.mod_eq_of_lt (by simp [U32.max, U32.numBits] at hp; omega)
  simp only [lift, bind_tc_ok]
  unfold capabilities.core.ipc.fresh.own_groups_loop
  generalize UScalar.cast .U32 pids = c at hc
  apply loop.spec_decr_nat
    (measure := fun (st : alloc.vec.Vec Std.U32 × Std.U32) => pids.val - st.2.val)
    (inv := fun (st : alloc.vec.Vec Std.U32 × Std.U32) => st.2.val ≤ pids.val ∧
      st.1.length = st.2.val ∧ ∀ k < st.2.val, (st.1.val[k]?).map (·.val) = some k)
  · rintro ⟨sp, p⟩ ⟨hle, hl, hk⟩
    simp only at hle hl hk ⊢
    unfold capabilities.core.ipc.fresh.own_groups_loop.body
    by_cases hlt : p < c
    · rw [if_pos hlt]
      have hlt' : p.val < pids.val := by rw [← hc]; exact hlt
      step*
      refine ⟨by omega, by simp [alloc.vec.Vec.length, space1_post, hl, p1_post], fun k hk' => ?_, by omega⟩
      rw [space1_post]
      have hl' : sp.val.length = p.val := hl
      rcases Nat.lt_or_ge k p.val with h | h
      · rw [List.getElem?_append_left (by omega)]; exact hk k h
      · have e : k = sp.val.length := by omega
        subst e; simp [hl']
    · rw [if_neg hlt]
      have : p.val = pids.val := by
        have : ¬ p.val < c.val := hlt
        omega
      simp only [WP.spec_ok]
      exact ⟨by rw [hl, this], fun k hk' => hk k (by omega)⟩
  · simp

/-- The pairs `Held::new` hands out before any call: generation 0 at each
preset index, `max endpoints notifications` of them, capped at 65536. -/
def Preset (e n : Std.Usize) (g i : Nat) : Prop := g = 0 ∧ i < min (max e.val n.val) 65536

theorem objects_new (p : Std.Usize) (h64 : System.Platform.numBits = 64) :
    capabilities.core.objects.Objects.new p ⦃ o =>
      ObjInv o (fun g i => g = 0 ∧ i < min p.val 65536) ⦄ := by
  have hnb : 16 < System.Platform.numBits := by omega
  unfold capabilities.core.objects.Objects.new capabilities.core.objects.OBJECTS
  simp only [obits]
  step*
  have hi : i.val = 65536 := by
    rw [i_post1, Usize.size, Usize.numBits, UScalarTy.numBits, h64]; rfl
  have hn : ∃ m : Std.Usize, (if p > i then ok i else ok p) = ok m ∧ m.val = min p.val 65536 := by
    by_cases hpi : p > i
    · exact ⟨i, if_pos hpi, by have : i.val < p.val := hpi; omega⟩
    · exact ⟨p, if_neg hpi, by have : ¬ i.val < p.val := hpi; omega⟩
  obtain ⟨m, hm, hmv⟩ := hn
  rw [hm, bind_tc_ok]
  step*
  have hv : v.val.length = m.val := v_post2
  have hv1 : v1.val.length = m.val := v1_post2
  have hv2 : v2.val.length = m.val := v2_post2
  refine ⟨(by simp only; omega), (by simp only; omega), (by simp only; omega),
    fun j x e => ?_, fun j hj => (by cases hj), List.nodup_nil, fun g j hs => ?_⟩
  · simp only [v_post1, List.getElem?_replicate] at e
    split at e <;> cases e; simp
  · obtain ⟨hg, hj⟩ := hs
    refine ⟨0#u64, ?_, by simp [hg], fun _ k hk => by cases hk⟩
    simp only [v_post1, List.getElem?_replicate]
    rw [if_pos (by omega)]

/-- **`new_ready`.** `Held::new` returns, and its state meets the premises
of `make` in the boot state of the specification, for the preset pairs. -/
theorem new_ready (P : Formal.Cap.Plat) (e n : Std.Usize) (h64 : System.Platform.numBits = 64) :
    capabilities.core.life.Held.new e n ⦃ h => MakeReady h (Formal.Cap.init P) (Preset e n) ⦄ := by
  unfold capabilities.core.life.Held.new capabilities.core.ipc.fresh.Ipc.new
  have hp : ∃ m : Std.Usize, (if e > n then ok e else ok n) = ok m ∧ m.val = max e.val n.val := by
    by_cases he : e > n
    · exact ⟨e, if_pos he, by have : n.val < e.val := he; omega⟩
    · exact ⟨n, if_neg he, by have : ¬ n.val < e.val := he; omega⟩
  obtain ⟨m, hm, hmv⟩ := hp
  rw [hm, bind_tc_ok]
  obtain ⟨o, ho, hoI⟩ := WP.spec_imp_exists (objects_new m h64)
  obtain ⟨sp, hs, -⟩ := WP.spec_imp_exists (own_groups_spec 0#usize (by simp))
  rw [ho, bind_tc_ok]
  simp only [capabilities.core.quota.Quota.new, capabilities.core.waits.Waits.Insts.CoreDefaultDefault.default,
    alloc.vec.Vec.Insts.CoreDefaultDefault.default, bind_tc_ok, hs, capabilities.core.ipc.notify.Notes.new]
  step*
  all_goals try rfl
  refine ⟨⟨rfl, rfl⟩, ?_, fun o k r hc => by simp [Formal.Cap.init] at hc⟩
  show ObjInv o (Preset e n)
  unfold Preset; rw [← hmv]; exact hoI

#print axioms NonosExtraction.SpaceMember.own_groups_spec
#print axioms NonosExtraction.SpaceMember.objects_new
#print axioms NonosExtraction.SpaceMember.new_ready
