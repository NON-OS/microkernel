/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When a device claim is removed, on the extracted code of
`src/hardware/broker/claim/stage_rule.rs`.

A claim is removed from the table of the broker only when nothing can still use it.
The theorem: `gone` is true exactly when the claim is being released (Leaving)
or its owner has exited (Exiting), no release is left to run, and no call is
still inside it. A claim that is being made, is in use, or has lost its owner
mid-creation is never removed by this rule. It never fails.
-/

import NonosExtraction.ModHardwareBrokerClaimStageRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_claim_stage_rule

set_option linter.hashCommand false

namespace NonosExtraction.ClaimGone

/-- The stages a claim may be removed from. -/
def leaving : hardware.broker.claim.types.Stage → Bool
  | .Leaving | .Exiting => true
  | _ => false

/-- **Removed only once released, with no release or call left inside.** -/
theorem gone_is_the_rule (s : hardware.broker.claim.types.Stage) (leavers inflight : Std.U32) :
    hardware.broker.claim.stage_rule.gone s leavers inflight =
      ok (leaving s && decide (leavers.val = 0 ∧ inflight.val = 0)) := by
  have z : ∀ x : Std.U32, (x = 0#u32) ↔ x.val = 0 :=
    fun x => ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩
  unfold hardware.broker.claim.stage_rule.gone
  cases s <;> simp only [leaving, bind_tc_ok, Bool.false_and, Bool.false_eq_true, if_false,
    Bool.true_and, if_true] <;>
    by_cases hl : leavers.val = 0 <;> by_cases hi : inflight.val = 0 <;>
    simp [z, hl, hi]

#print axioms NonosExtraction.ClaimGone.gone_is_the_rule

end NonosExtraction.ClaimGone
