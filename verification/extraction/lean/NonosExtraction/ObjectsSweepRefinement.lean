/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::sweep` keeps `ObjInv`** (F-6), over the extraction of
the capability core with `core::make` and `core::sweep`. `sweep_inv`: from
`ObjInv objs S`, `sweep` returns, whatever the tables, queues,
notification words, wait lists and quota hold; `ObjInv` holds of the
objects it leaves for the same pairs, the objects keep their number of
indices, it frees at most that many, and of the IPC state it changes
only the queues.
-/

import NonosExtraction.ObjectsNamedRefinement
import NonosExtraction.ObjectsReleaseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList
open NonosExtraction.CapCoreView (ObjInv)

set_option linter.hashCommand false

namespace NonosExtraction.CapObjects

@[step]
theorem release_step (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop)
    (i : Std.Usize) (I : ObjInv o S) :
    capabilities.core.objects.Objects.release o i ⦃ o' =>
      ObjInv o' S ∧ o'.used.val.length = o.used.val.length ⦄ := by
  obtain ⟨o', h, I', fr⟩ := release_inv o S i I
  rw [h]; exact (WP.spec_ok _).mpr ⟨I', fr.1⟩

@[step]
theorem quota_step (q : capabilities.core.quota.Quota) (i : Std.Usize) :
    capabilities.core.quota.Quota.release q i ⦃ _ => True ⦄ := by
  obtain ⟨q', h⟩ := quota_release_ok q i
  rw [h]; exact (WP.spec_ok _).mpr trivial

/-- What the sweep loop keeps from one index to the next. -/
def SweepInv (S : Nat → Nat → Prop) (n : Nat) (named : alloc.vec.Vec Bool)
    (ipc0 : capabilities.core.ipc.types.Ipc)
    (st : capabilities.core.objects.Objects × capabilities.core.ipc.types.Ipc ×
      capabilities.core.ipc.notify.Notes × capabilities.core.quota.Quota ×
      Std.Usize × Std.Usize) : Prop :=
  ObjInv st.1 S ∧ st.1.used.val.length = n ∧ named.val.length = n ∧
    st.2.2.2.2.1.val ≤ st.2.2.2.2.2.val ∧ st.2.2.2.2.2.val ≤ n ∧
    { st.2.1 with queues := ipc0.queues } = ipc0

theorem sweep_loop_inv (objs : capabilities.core.objects.Objects)
    (ipc : capabilities.core.ipc.types.Ipc) (notes : capabilities.core.ipc.notify.Notes)
    (waiting : Slice (alloc.vec.Vec Std.U32)) (quota : capabilities.core.quota.Quota)
    (named : alloc.vec.Vec Bool) (S : Nat → Nat → Prop) (n : Nat)
    (h0 : SweepInv S n named ipc (objs, ipc, notes, quota, 0#usize, 0#usize)) :
    capabilities.core.sweep.sweep_loop objs ipc notes waiting quota named 0#usize 0#usize
      ⦃ r => ObjInv r.2.1 S ∧ r.2.1.used.val.length = n ∧ r.1.val ≤ n ∧
        { r.2.2.1 with queues := ipc.queues } = ipc ⦄ := by
  unfold capabilities.core.sweep.sweep_loop
  apply loop.spec_decr_nat
    (measure := fun (st : capabilities.core.objects.Objects × capabilities.core.ipc.types.Ipc ×
      capabilities.core.ipc.notify.Notes × capabilities.core.quota.Quota ×
      Std.Usize × Std.Usize) => n - st.2.2.2.2.2.val)
    (inv := SweepInv S n named ipc)
  · rintro ⟨o, ip, nt, q, fr, i⟩ ⟨I, hl, hn, hf, hi, hip⟩
    simp only at I hl hn hf hi hip
    unfold capabilities.core.sweep.sweep_loop.body
    step*
    · apply WP.spec_bind (Pₘ := fun _ => True)
      · split <;> step*
      · intro w _
        step*
        apply WP.spec_bind (Pₘ := fun (t : capabilities.core.objects.Objects ×
            alloc.vec.Vec capabilities.core.ipc.types.Queue ×
            capabilities.core.ipc.notify.Notes × capabilities.core.quota.Quota × Std.Usize) =>
          ObjInv t.1 S ∧ t.1.used.val.length = n ∧ t.2.2.2.2.val ≤ i.val + 1)
        · split
          · step*
            split
            all_goals (try (rw [imu ip.queues i (by scalar_tac)]))
            all_goals simp only [bind_tc_ok]
            all_goals split
            all_goals (try (rw [imu nt.word i (by scalar_tac)]))
            all_goals simp only [bind_tc_ok]
            all_goals step*
          · exact (WP.spec_ok _).mpr ⟨I, hl, by simp only; omega⟩
        · rintro ⟨o1, v, nt1, q1, fr1⟩ ⟨I1, hl1, hf1⟩
          step*
          refine ⟨⟨I1, hl1, hn, ?_, ?_, ?_⟩, ?_⟩ <;> try scalar_tac
  · exact h0

theorem sweep_inv (objs : capabilities.core.objects.Objects)
    (tables : Slice capabilities.core.types.Table) (ipc : capabilities.core.ipc.types.Ipc)
    (notes : capabilities.core.ipc.notify.Notes) (waiting : Slice (alloc.vec.Vec Std.U32))
    (quota : capabilities.core.quota.Quota) (S : Nat → Nat → Prop) (I : ObjInv objs S) :
    capabilities.core.sweep.sweep objs tables ipc notes waiting quota ⦃ r =>
      ObjInv r.2.1 S ∧ r.2.1.used.val.length = objs.used.val.length ∧
        r.1.val ≤ objs.used.val.length ∧ { r.2.2.1 with queues := ipc.queues } = ipc ⦄ := by
  unfold capabilities.core.sweep.sweep
  step*
  exact sweep_loop_inv objs ipc notes waiting quota named S _
    ⟨I, rfl, by simp_all, by simp, by simp, rfl⟩

#print axioms release_step
#print axioms quota_step
#print axioms sweep_loop_inv
#print axioms sweep_inv

end NonosExtraction.CapObjects
