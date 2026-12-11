/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A write of one slot, read as the state of the specification (`abs_put`): tables
that differ from `t` only in the capability at `d`, with every table
liveness and mask kept, are the specification `put` of that capability
into `abs t`. Copy, Mint, Move and Delete each end in such a write.
-/

import NonosExtraction.CapCoreRowsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem cellN_put {t u : Tables} {d : SlotRef} {v : Option Cap}
    (hc : ∀ y, cell u y = if y = d then v else cell t y) (p h : Nat) :
    cellN u p h = if p = d.pid.val ∧ h = d.handle.val then v else cellN t p h := by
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
      rw [if_neg this]
  · rename_i hp
    have : ¬ (p = d.pid.val ∧ h = d.handle.val) := fun e => hp (e.1 ▸ d.pid.hBounds)
    rw [if_neg this]

/-- **One slot written, in the specification.** -/
theorem abs_put (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) {t u : Tables}
    (c c' : Std.U64) {d : SlotRef} {v : Option Cap}
    (hc : ∀ y, cell u y = if y = d then v else cell t y) (hr : SameRows t u) :
    abs kd base u c' = { (abs kd base t c).put (absSlot d) (v.map (absCap kd)) with clock := c'.val } := by
  unfold abs Formal.Cap.St.put
  simp only
  congr 1
  funext p
  rw [liveN_rows hr, maskN_rows hr]
  split
  · simp only [Option.map_some]
    congr 1
    congr 1
    funext h
    rw [cellN_put hc]
    simp only [absSlot]
    split
    · rfl
    · rfl
  · rename_i hn
    rfl

end NonosExtraction.CapCoreView
