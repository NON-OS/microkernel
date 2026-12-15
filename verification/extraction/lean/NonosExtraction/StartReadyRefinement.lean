/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The kernel state `Held::new` returns meets the premises of both run
refinements** (F-6). `good_nil`: no tables are `Good`. `new_start`:
`Held::new` returns a state that is `Ready` for `run_refines` and
`runs_reachable` and meets `MakeReady` for `make`, both in the boot state
of the specification, on a 64-bit platform.
-/
import NonosExtraction.HeldNewRefinement
import NonosExtraction.CapCoreLifeReadyRefinement
open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem good_nil (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables)
    (h : t.val = []) : Good P kd t := by
  have hc : ∀ y, cell t y = none := fun y => by unfold cell; rw [h]; rfl
  have hp : ∀ y, parV t y = none := fun y => by unfold parV; rw [hc]; rfl
  have hl : ∀ y, lnk t y = capabilities.core.links.Link.NONE := fun y => by unfold lnk; rw [h]; rfl
  refine ⟨⟨⟨fun p => ⟨[], ?_, List.nodup_nil, ?_⟩, ?_, ?_, ?_⟩, ?_, ?_⟩, ?_, ?_, ?_⟩
  · rw [hl]; unfold capabilities.core.links.Link.NONE; exact Sibs.nil none
  · intro y; simp [hp]
  · intro y e; exact absurd (hc y) e
  · intro y _; rw [hl]; unfold capabilities.core.links.Link.NONE; exact ⟨rfl, rfl⟩
  · intro y d
    cases d with
    | child e => rw [hp] at e; cases e
    | up _ e => rw [hp] at e; cases e
  · intro y z e; rw [hp] at e; cases e
  · intro y e; unfold okB at e; rw [h] at e; cases e
  · intro T hT; rw [h] at hT; cases hT
  · show t.val.length ≤ 2 ^ 32; rw [h]; simp
  · intro y k e; rw [hc] at e; cases e

/-- The clock of `Held::new` is 1, its tables and per-thread IPC vectors
are empty, and no queue of its endpoints holds a thread. -/
theorem new_shape (e n : Std.Usize) (h64 : System.Platform.numBits = 64) :
    capabilities.core.life.Held.new e n ⦃ h => h.clock = 1#u64 ∧ (tabs h).val = [] ∧ h.ipc.th.val = [] ∧
      h.ipc.space.val = [] ∧ h.ipc.next.val = [] ∧ h.ipc.inbox.val = [] ∧
      h.ipc.reply_to.val = [] ∧ ∀ q ∈ h.ipc.queues.val, q.head = none ∧ q.tail = none ⦄ := by
  unfold capabilities.core.life.Held.new capabilities.core.ipc.fresh.Ipc.new
  have hp : ∃ m : Std.Usize, (if e > n then ok e else ok n) = ok m := by
    by_cases he : e > n
    · exact ⟨e, if_pos he⟩
    · exact ⟨n, if_neg he⟩
  obtain ⟨m, hm⟩ := hp
  rw [hm, bind_tc_ok]
  obtain ⟨o, ho, -⟩ := WP.spec_imp_exists (objects_new m h64)
  obtain ⟨sp, hs, hsl, -⟩ := WP.spec_imp_exists (own_groups_spec 0#usize (by simp))
  rw [ho, bind_tc_ok]
  simp only [capabilities.core.quota.Quota.new, capabilities.core.waits.Waits.Insts.CoreDefaultDefault.default,
    alloc.vec.Vec.Insts.CoreDefaultDefault.default, bind_tc_ok, hs, capabilities.core.ipc.notify.Notes.new]
  step*
  all_goals try rfl
  have hsl' : sp.val.length = 0 := hsl
  refine ⟨rfl, ?_, List.eq_nil_of_length_eq_zero hsl', ?_, ?_, ?_, fun q hq => ?_⟩
  all_goals simp_all [List.mem_replicate]

/-- **`new_start`.** `Held::new` returns a state that is `Ready` for the
run refinements and meets `MakeReady` for `make`, in the boot state of the
specification. -/
theorem new_start (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (e n : Std.Usize)
    (h64 : System.Platform.numBits = 64) :
    capabilities.core.life.Held.new e n ⦃ h =>
      Ready P kd (Formal.Cap.init P) (tabs h) h.ipc ∧
      MakeReady h (Formal.Cap.init P) (Preset e n) ⦄ := by
  obtain ⟨h, eh, hr⟩ := WP.spec_imp_exists (new_ready P e n h64)
  obtain ⟨h', eh', -, ht, hth, hsp, hnx, hib, hrt, hq⟩ := WP.spec_imp_exists (new_shape e n h64)
  rw [eh] at eh' ⊢; cases eh'
  simp only [WP.spec_ok]
  refine ⟨⟨good_nil P kd _ ht, ?_, ?_, ?_, ?_, ?_, ?_⟩, hr⟩
  · have l : ∀ {α : Type} (v : alloc.vec.Vec α), v.val = [] → v.length = 0 :=
      fun v e => by simp [alloc.vec.Vec.length, e]
    refine ⟨?_, ?_, ?_, fun i q e x hx => ?_, fun p q e => ?_, ?_, fun i q e x hx => ?_,
      fun p x e => ?_⟩
    · rw [l _ hth, l _ hsp]
    · rw [l _ hth, l _ hib]
    · rw [l _ hth, l _ hrt]
    · rw [(hq q (List.mem_of_getElem? e)).1] at hx; cases hx
    · rw [hrt] at e; cases e
    · rw [l _ hth, l _ hnx]
    · rw [(hq q (List.mem_of_getElem? e)).2] at hx; cases hx
    · rw [hnx] at e; cases e
  · rw [hth]; simp
  · intro q _; rfl
  · intro q _
    refine ⟨?_, rfl, rfl⟩
    show q = spaceAbs (tabs h).length q capabilities.core.ipc.types.NO_TABLE
    unfold spaceAbs; rw [if_pos ⟨by simp [Slice.length, ht], rfl⟩]
  · simp [Slice.length, ht]
  · intro q x y e; rw [hth] at e; cases e

#print axioms NonosExtraction.SpaceMember.good_nil
#print axioms NonosExtraction.SpaceMember.new_shape
#print axioms NonosExtraction.SpaceMember.new_start
