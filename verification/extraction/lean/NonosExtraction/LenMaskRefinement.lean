/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A class mask change keeps one member list and one owner per table.**
`set_mask_len`: after `mask::set_mask` (src/capabilities/core/mask.rs),
as Aeneas extracted it, `SameLen` still holds. `narrow` keeps the number
of tables (`narrow_spec`) and the member lists and owners are not
touched. The premises are the ones `set_mask_refines` takes for `narrow`: `Good` tables, a clock
with room, `pid` acting and the new mask within the ceiling.
-/
import NonosExtraction.LenRunRefinement
import NonosExtraction.CapCoreSetMaskRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem set_mask_len (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64) (gone : Std.Usize)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hceil : Formal.Within m.val P.ceiling) (hl : SameLen h)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) : SameLen h' := by
  let base' : Formal.Cap.St := { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length }
  have hA : absI kd base (tabs h) h.ipc h.clock = abs kd base' (tabs h) h.clock := rfl
  unfold capabilities.core.mask.set_mask at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨g, s1, i⟩, es, e⟩ := bind_ok_inv e
    have hn := spec_of (NonosExtraction.CapCoreMask.narrow_spec P kd base' (tabs h) h.clock pid m G
      h64 (NonosExtraction.CapCoreMask.liveB_of_acts hacts) hclk
      (by rw [← hA]; exact hacts) hceil) es
    have hlen : s1.val.length = h.tables.val.length := hn.2.1
    unfold SameLen at *
    simp at e
    by_cases hg : 0 < g.val
    · rw [if_pos hg] at e
      obtain ⟨_, -, e⟩ := bind_ok_inv e
      obtain ⟨-, rfl⟩ := e
      exact ⟨hl.1.trans hlen.symm, hl.2.trans hlen.symm⟩
    · rw [if_neg hg] at e
      obtain ⟨-, rfl⟩ := e
      exact ⟨hl.1.trans hlen.symm, hl.2.trans hlen.symm⟩
  · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e; exact hl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.set_mask_len
