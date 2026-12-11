/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Every call of the capability core keeps its state invariant** (`step_inv`),
on the extracted code of `src/capabilities/core/step.rs`, on every outcome,
when the tables' slots twice over fit in a `usize`.
-/

import NonosExtraction.CapCoreInvMoveRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem step_inv (t : Tables) (clock : Std.U64) (c : Std.U32) (call : capabilities.core.types.Call)
    (I : CoreInv t) (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.step.step t clock c call ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  unfold capabilities.core.step.step
  rw [live_spec]; simp only [bind_tc_ok]
  split
  · match call with
    | .Copy hs hd rights => exact derive_inv t clock c hs hd rights none I
    | .Mint hs hd rights b => exact derive_inv t clock c hs hd rights (some b) I
    | .Move hs hd => exact move_inv t clock c hs hd I hsz
    | .Delete h => exact delete_inv t clock c h I hsz
    | .Revoke h => exact revoke_inv t clock c h I hsz
  · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩

#print axioms step_inv

end NonosExtraction.CapCoreView
