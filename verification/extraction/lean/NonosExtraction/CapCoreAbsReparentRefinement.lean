/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`reparent` followed by one slot write, read as the specification state
(`abs_reparent_put`): every capability re-pointed as `Formal.Cap.reparent`
does, then the specification `put`. Move and Delete each end this way.
-/

import NonosExtraction.CapCoreReparentLoopRefinement
import NonosExtraction.CapCoreAbsPutRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem absCap_repoint (kd : Std.U8 → Formal.Cap.Kind) (fr : SlotRef) (tp : Option SlotRef) (k : Cap) :
    absCap kd (repoint fr tp k) = Formal.Cap.reparent (absSlot fr) (tp.map absSlot) (absCap kd k) := by
  unfold repoint Formal.Cap.reparent
  by_cases h : k.parent = some fr
  · have : (absCap kd k).parent = some (absSlot fr) := by simp [absCap, h]
    rw [if_pos h, if_pos this]; rfl
  · have : ¬ (absCap kd k).parent = some (absSlot fr) := by
      intro e; apply h
      simp only [absCap, Option.map_eq_some_iff] at e
      obtain ⟨a, ha, hb⟩ := e
      rw [ha, absSlot_inj hb]
    rw [if_neg h, if_neg this]

theorem cellN_put_map {t u : Tables} {d : SlotRef} {v : Option Cap} {f : Cap → Cap}
    (hc : ∀ y, cell u y = if y = d then v else (cell t y).map f) (p h : Nat) :
    cellN u p h = if p = d.pid.val ∧ h = d.handle.val then v else (cellN t p h).map f := by
  unfold cellN
  split
  · rename_i hp
    split
    · rename_i hh
      rw [hc]
      have : (refOf p h hp hh = d) ↔ (p = d.pid.val ∧ h = d.handle.val) := by
        constructor
        · intro e; rw [← e, refOf_pid, refOf_handle]; exact ⟨rfl, rfl⟩
        · rintro ⟨e1, e2⟩
          apply absSlot_inj; rw [absSlot_refOf]; simp [absSlot, e1, e2]
      by_cases hd : p = d.pid.val ∧ h = d.handle.val
      · rw [if_pos (this.2 hd), if_pos hd]
      · rw [if_neg (fun e => hd (this.1 e)), if_neg hd]
    · rename_i hh
      have : ¬ (p = d.pid.val ∧ h = d.handle.val) := fun e => hh (e.2 ▸ d.handle.hBounds)
      rw [if_neg this]; rfl
  · rename_i hp
    have : ¬ (p = d.pid.val ∧ h = d.handle.val) := fun e => hp (e.1 ▸ d.pid.hBounds)
    rw [if_neg this]; rfl

theorem abs_reparent_put (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) {t u : Tables}
    (c c' : Std.U64) {d fr : SlotRef} {tp : Option SlotRef} {v : Option Cap}
    (hc : ∀ y, cell u y = if y = d then v else (cell t y).map (repoint fr tp)) (hr : SameRows t u) :
    abs kd base u c' =
      { ((abs kd base t c).mapCaps fun _ k =>
          some (Formal.Cap.reparent (absSlot fr) (tp.map absSlot) k)).put (absSlot d) (v.map (absCap kd))
        with clock := c'.val } := by
  unfold abs Formal.Cap.St.put Formal.Cap.St.mapCaps
  simp only
  congr 1
  funext p
  rw [liveN_rows hr, maskN_rows hr]
  split
  · simp only [Option.map_some]
    congr 1
    congr 1
    funext h
    rw [cellN_put_map hc]
    simp only [absSlot]
    split
    · rfl
    · cases cellN t p h <;> simp [absCap_repoint, absSlot]
  · rfl

end NonosExtraction.CapCoreView
