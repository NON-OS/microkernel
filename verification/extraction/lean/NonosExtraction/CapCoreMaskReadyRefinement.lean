/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The class mask change leaves a state fit for the next call (F-6).**
`set_mask_ready`: every `mask::set_mask` that returns leaves a `Ready`
state, under the premises of `narrow_spec` (the caller acts, the mask stays
within the ceiling, the clock has room). `narrow` keeps `Good` and the
number of tables; the wake of the emptied slots is `ready_next`.
`steps_reachable`: a chain of specification steps from a reachable state
ends in a reachable state.
-/

import NonosExtraction.CapCoreSetMaskRefinement
import NonosExtraction.CapCoreLifeReadyRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem steps_reachable {P : Formal.Cap.Plat} {s s' : Formal.Cap.St}
    (hr : Formal.Cap.Reachable P s) (st : Steps P s s') : Formal.Cap.Reachable P s' := by
  induction st with
  | refl => exact hr
  | tail _ hs ih => exact Formal.Cap.Reachable.step ih hs

/-- **Every `set_mask` that returns leaves a `Ready` state.** -/
theorem set_mask_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (m : Std.U64) (gone : Std.Usize) (h' : capabilities.core.life.Held)
    (h64 : System.Platform.numBits = 64) (R : Ready P kd base (tabs h) h.ipc)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hceil : Formal.Within m.val P.ceiling)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) :
    Ready P kd base (tabs h') h'.ipc := by
  unfold capabilities.core.mask.set_mask at e
  obtain ⟨b, _, e⟩ := bind_ok_inv e
  cases b with
  | false => simp only [Bool.false_eq_true, if_false] at e; cases e; exact R
  | true =>
    simp only [if_true, lift, bind_tc_ok, alloc.vec.Vec.deref_mut] at e
    obtain ⟨⟨g, s1, i⟩, hs, e⟩ := bind_ok_inv e
    obtain ⟨G1, hlen, _⟩ := spec_of (CapCoreMask.narrow_spec P kd
      { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length } (tabs h) h.clock pid m R.good h64
      (CapCoreMask.liveB_of_acts hacts) hclk hacts hceil) hs
    have hlen' : s1.length = (tabs h).length := hlen
    by_cases hg : g > 0#usize
    · replace e : (if g > 0#usize then _ else _) = _ := e
      rw [if_pos hg] at e
      obtain ⟨⟨w, i1⟩, hc, e⟩ := bind_ok_inv e
      cases e
      exact ready_next R G1 hlen' (Or.inr ⟨w, hc⟩)
    · replace e : (if g > 0#usize then _ else _) = _ := e
      rw [if_neg hg] at e
      cases e
      exact ready_next R G1 hlen' (Or.inl rfl)

#print axioms set_mask_ready

end NonosExtraction.CapCoreView
