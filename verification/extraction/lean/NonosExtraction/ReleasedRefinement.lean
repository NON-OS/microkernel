/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The wake after a step.** `held::run`, `held::set_class_mask` and
`held::leave_process` (src/capabilities/held.rs) call
`capabilities::core::notice::released` on the state the core step left,
then wake the threads it returns. `released_frame`: it returns, and the
state after it is the state before with only `waits` changed.
`released_step`: the abstraction `absI` reads tables, IPC and the clock,
never `waits`, so a core step that `run_refines`, `set_mask_refines` or a
leave refinement proves reaches the state `released` leaves as well. The
one premise, `hroom`, is that `actor` and `via` together hold at most
`usize::MAX` entries: both are vectors in the kernel heap.
-/
import NonosExtraction.ReleasedLoopRefinement
import NonosExtraction.CapCoreLifeRunRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.Released
open NonosExtraction.CapCoreView

theorem stir_notes_frame (h : Held) (gone : alloc.vec.Vec Std.U32)
    (hroom : gone.length + h.waits.via.length ≤ Std.Usize.max) :
    capabilities.core.notice.stir_notes h gone ⦃ r => r.1 = { h with waits := r.1.waits } ⦄ := by
  unfold capabilities.core.notice.stir_notes
  step with stir_notes_loop_kept h gone hroom
  obtain ⟨e1, e2, e3, e4, e5, e6, e7, e8⟩ := v_post
  simp only at e1 e2 e3 e4 e5 e6 e7 e8
  rw [e1, e2, e3, e4, e5, e6, e7, e8]

theorem released_frame (h : Held)
    (hroom : h.waits.actor.length + h.waits.via.length ≤ Std.Usize.max) :
    capabilities.core.notice.released h ⦃ r => r.2 = { h with waits := r.2.waits } ⦄ := by
  unfold capabilities.core.notice.released
  step with stirred_ok h as ⟨out, hout⟩
  step with stir_notes_frame h out (by scalar_tac) as ⟨r, g, hr⟩
  simpa using hr

/-- A core step to `h` is a core step to the state `released h` leaves. -/
theorem released_step (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (A : Formal.Cap.St) (h : Held)
    (hroom : h.waits.actor.length + h.waits.via.length ≤ Std.Usize.max)
    (hstep : Formal.Cap.Step P A (absI kd base (tabs h) h.ipc h.clock)) :
    ∃ w h', capabilities.core.notice.released h = ok (w, h') ∧
      Formal.Cap.Step P A (absI kd base (tabs h') h'.ipc h'.clock) := by
  have hs := released_frame h hroom
  cases e : capabilities.core.notice.released h with
  | ok r =>
    rw [e] at hs
    obtain ⟨w, h'⟩ := r
    simp only [WP.spec_ok] at hs
    refine ⟨w, h', rfl, ?_⟩
    rw [hs]
    exact hstep
  | fail _ => rw [e] at hs; simp at hs
  | div => rw [e] at hs; simp at hs

end NonosExtraction.Released

#print axioms NonosExtraction.Released.stir_notes_frame
#print axioms NonosExtraction.Released.released_frame
#print axioms NonosExtraction.Released.released_step
