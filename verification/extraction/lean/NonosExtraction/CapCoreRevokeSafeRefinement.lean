/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`revoke::revoke`, on the extracted code of `src/capabilities/core/revoke.rs`,
on every outcome: it never fails, and the tables it returns are the tables it
was given with a subset of `a` derivations emptied, nothing outside them
(`revoke_safe`). On `IndexBroken` that subset may be partial, and the clock
is not advanced; on `BadHandle`, `Empty` and `ClockExhausted` nothing
changes. That every derivation is emptied when the index holds is the
completeness half, proved separately.
-/

import NonosExtraction.CapCoreWalkSafeRefinement
import NonosExtraction.CapCoreRebuildRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem cleared_trans {t u w : Tables} {a : SlotRef} (h1 : Cleared t u a) (h2 : Cleared u w a) :
    Cleared t w a := by
  intro y
  rcases h2 y with he | ⟨hn, hd⟩
  · rw [he]; exact h1 y
  · exact Or.inr ⟨hn, descV_of_cleared h1 hd⟩

theorem cleared_of_cells {t u : Tables} {a : SlotRef} (h : ∀ x, cell u x = cell t x) :
    Cleared t u a := fun y => Or.inl (h y)

/-- **What revoke can do to the tables, on every outcome.** -/
theorem revoke_safe (t : Tables) (clock : Std.U64) (pid h : Std.U32) :
    capabilities.core.revoke.revoke t clock pid h ⦃ r =>
      Cleared t r.2.1 ⟨pid, h⟩ ∧
      (r.1 = .Err .IndexBroken → r.2.2 = clock) ∧
      (r.1 = .Err .BadHandle ∨ r.1 = .Err .Empty ∨ r.1 = .Err .ClockExhausted →
        r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.revoke.revoke
  rw [handle_ok_spec]; simp only [bind_tc_ok]
  split
  · rw [get_spec]; simp only [bind_tc_ok]
    split
    · simp [cleared_refl]
    · simp only [lift, bind_tc_ok]
      split
      · simp [cleared_refl]
      · step with walk_safe
        split
        · simp_all
        · step with rebuild_cells
          step with walk_safe
          have hc : Cleared t tables3 ⟨pid, h⟩ :=
            cleared_trans (cleared_trans b2_post (cleared_of_cells tables2_post)) b3_post
          split <;> simp_all
  · simp [cleared_refl]

end NonosExtraction.CapCoreView
