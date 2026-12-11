/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The state Copy and Mint leave, read as the specification state
(`abs_derive`): the derived capability written into the empty destination,
with the clock one on, is the specification `derivePost`.
-/

import NonosExtraction.CapCoreAdmitsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The capability Copy and Mint write. -/
def derived (k : Cap) (rights : Std.U16) (b : Std.U64) (src : SlotRef) (clock : Std.U64) : Cap :=
  { k with rights := rights, badge := b, parent := some src, born := clock }

theorem abs_derive (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (clock n : Std.U64) (src dst : SlotRef) (k : Cap) (rights : Std.U16) (b : Std.U64)
    (hok : okB t dst.pid dst.handle = true) (hn : n.val = clock.val + 1) :
    abs kd base (putV t dst (some (derived k rights b src clock))) n =
    Formal.Cap.derivePost (abs kd base t clock) (absSlot src) (absSlot dst) (absCap kd k)
      rights.val b.val := by
  have hc : ∀ y, cell (putV t dst (some (derived k rights b src clock))) y =
      if y = dst then some (derived k rights b src clock) else cell t y := fun y => by
    rw [cell_putV]; by_cases hy : y = dst <;> simp [hy, hok]
  rw [abs_put kd base clock n hc (rows_putV _ _ _)]
  unfold Formal.Cap.derivePost Formal.Cap.St.tick
  simp only [Option.map_some]
  congr 1

end NonosExtraction.CapCoreView
