/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The `stir_notes` loop changes only the wait records.**
`stir_notes` (src/capabilities/core/notice.rs) walks `via` by index and
unlists each thread whose slot no longer names the object it waited on.
`stir_notes_loop_kept`: the loop returns, and every field of `Held` it
hands back other than the wait records is the field it started from.
-/
import NonosExtraction.ReleasedReturnsRefinement
import NonosExtraction.CapCoreIpcViewRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.Released
open NonosExtraction.CapCoreView

/-- What `stir_notes` leaves of `h`: every field but the wait records. -/
def Kept (h : Held) (y : alloc.vec.Vec capabilities.core.types.Table × alloc.vec.Vec Std.Usize ×
    alloc.vec.Vec (alloc.vec.Vec Std.U32) × capabilities.core.objects.Objects ×
    capabilities.core.quota.Quota × alloc.vec.Vec (Option (Std.U32 × capabilities.core.waits.Op)) ×
    alloc.vec.Vec Bool × alloc.vec.Vec Std.U32 × alloc.vec.Vec (alloc.vec.Vec Std.U32) ×
    alloc.vec.Vec (Option (Std.Usize × Std.U32 × Std.U64)) × capabilities.core.ipc.types.Ipc ×
    capabilities.core.ipc.notify.Notes × Std.U64 × alloc.vec.Vec Std.U32) : Prop :=
  y.1 = h.tables ∧ y.2.1 = h.owners ∧ y.2.2.1 = h.members ∧ y.2.2.2.1 = h.objects ∧
    y.2.2.2.2.1 = h.quota ∧ y.2.2.2.2.2.2.2.2.2.2.1 = h.ipc ∧
    y.2.2.2.2.2.2.2.2.2.2.2.1 = h.notes ∧ y.2.2.2.2.2.2.2.2.2.2.2.2.1 = h.clock

theorem stir_notes_loop_kept (h : Held) (gone : alloc.vec.Vec Std.U32)
    (hroom : gone.length + h.waits.via.length ≤ Std.Usize.max) :
    capabilities.core.notice.stir_notes_loop h gone 0#usize ⦃ y => Kept h y ⦄ := by
  unfold capabilities.core.notice.stir_notes_loop
  apply loop.spec_decr_nat
    (measure := fun (s : Held × alloc.vec.Vec Std.U32 × Std.Usize) =>
      h.waits.via.length + 1 - s.2.2.val)
    (inv := fun s => s.1 = { h with waits := s.1.waits } ∧
      s.1.waits.via.length = h.waits.via.length ∧
      s.2.1.length ≤ gone.length + s.2.2.val ∧ s.2.2.val ≤ h.waits.via.length)
  · rintro ⟨h1, g1, t1⟩ ⟨e1, hv, hl, ht⟩
    simp only at e1 hv hl ht
    have et : h1.tables = h.tables := by rw [e1]
    have eo : h1.owners = h.owners := by rw [e1]
    have em : h1.members = h.members := by rw [e1]
    have eb : h1.objects = h.objects := by rw [e1]
    have eqq : h1.quota = h.quota := by rw [e1]
    have ei : h1.ipc = h.ipc := by rw [e1]
    have en : h1.notes = h.notes := by rw [e1]
    have ec : h1.clock = h.clock := by rw [e1]
    clear e1
    dsimp only
    unfold capabilities.core.notice.stir_notes_loop.body
    dsimp only
    split
    · rename_i hlt
      have hlt' : t1.val < h.waits.via.length := by scalar_tac
      step*
      rcases o with _ | t2
      · simp only [bind_tc_ok]
        step*
        simp only [et, eo, em, eb, eqq, ei, en, ec, true_and]
        refine ⟨hv, by scalar_tac, by scalar_tac, by scalar_tac⟩
      · obtain ⟨i, n, obj⟩ := t2
        obtain ⟨o1, ho1⟩ := named_ok h1 (spaceV h1.ipc (UScalar.cast UScalarTy.U32 t1)) n
        simp only [bind_tc_ok, lift, space_of_spec]
        show (do
          let (w, gone1) ← (do
            let o1 ← capabilities.core.notice.named h1 (spaceV h1.ipc (UScalar.cast UScalarTy.U32 t1)) n
            let same ← match o1 with
              | none => ok false
              | some o2 => ok (decide (o2 = obj))
            if same = true then ok (h1.waits, g1) else do
              let w1 ← h1.waits.unlist (UScalar.cast UScalarTy.U32 t1)
              let gone2 ← g1.push (UScalar.cast UScalarTy.U32 t1)
              ok (w1, gone2))
          let t1 ← t1 + 1#usize
          ok (ControlFlow.cont ({ h1 with waits := w }, gone1, t1))) ⦃ _ ⦄
        simp only [ho1, bind_tc_ok]
        rcases o1 with _ | o2 <;> simp only [bind_tc_ok] <;> split
        all_goals first
          | (step*
             simp only [et, eo, em, eb, eqq, ei, en, ec, true_and]
             exact ⟨hv, by scalar_tac, by scalar_tac, by scalar_tac⟩)
          | (obtain ⟨w1, hw1, hwl, -⟩ := unlist_ok h1.waits (UScalar.cast UScalarTy.U32 t1)
             simp only [hw1, bind_tc_ok]
             have hpush : g1.length < Usize.max := by scalar_tac
             step*
             all_goals
               simp only [et, eo, em, eb, eqq, ei, en, ec, true_and]
               refine ⟨by rw [hwl, hv], ?_, by scalar_tac, by scalar_tac⟩
               simp_all only [alloc.vec.Vec.length, List.length_append, List.length_singleton]
               scalar_tac)
    · simp only [WP.spec_ok]
      exact ⟨et, eo, em, eb, eqq, ei, en, ec⟩
  · simp

end NonosExtraction.Released

#print axioms NonosExtraction.Released.stir_notes_loop_kept
