/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`revoke::revoke` over a well-formed index, on the extracted code of
`src/capabilities/core/revoke.rs` (`revoke_complete`): for an occupied slot
and a clock below its limit, with twice the slots plus two fitting in a
`usize`, it succeeds, advances the clock by one, keeps the index well-formed,
and empties exactly the slots derived from the revoked one.
-/

import NonosExtraction.CapCoreWalkCompleteRefinement
import NonosExtraction.CapCoreRevokeSafeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

theorem revoke_complete (t : Tables) (clock : Std.U64) (pid h : Std.U32) (O : IdxOk t)
    (hc : cell t ⟨pid, h⟩ ≠ none) (hclk : clock.val < U64.max)
    (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.revoke.revoke t clock pid h ⦃ r =>
      r.1 = .Ok () ∧ r.2.2.val = clock.val + 1 ∧ IdxOk r.2.1 ∧
      ∀ y, cell r.2.1 y = if DescV t y ⟨pid, h⟩ then none else cell t y ⦄ := by
  unfold capabilities.core.revoke.revoke
  have hok := okB_of_cell hc
  rw [handle_ok_spec]; simp only [hok, if_true, bind_tc_ok]
  rw [get_spec]
  simp only [bind_tc_ok, lift]
  have hn : ¬ (core.option.Option.is_none (cell t ⟨pid, h⟩) = true) := by
    cases e : cell t ⟨pid, h⟩
    · exact absurd e hc
    · simp [core.option.Option.is_none]
  simp only [hn, if_false, Bool.false_eq_true]
  have hadd : ∃ n : Std.U64, U64.checked_add clock 1#u64 = some n ∧ n.val = clock.val + 1 := by
    have := U64.checked_add_bv_spec clock 1#u64
    revert this
    cases U64.checked_add clock 1#u64 with
    | none => intro h; simp at h; omega
    | some n => intro h; exact ⟨n, rfl, by simpa using h.2.1⟩
  obtain ⟨n, hn1, hn2⟩ := hadd
  rw [hn1]
  simp only
  step with walk_complete t ⟨pid, h⟩ O hsz
  simp only [b2_post1, if_true, WP.spec_ok]
  exact ⟨trivial, hn2, b2_post2, b2_post3⟩

end NonosExtraction.CapCoreView
