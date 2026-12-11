/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which device-wipe phases the timer steps of the broker, on the extracted code of
`src/hardware/broker/claim/wipe/due_rule.rs`.

Between owners a claimed device goes through a wipe: owed, a function reset or
a power cycle, and a recheck. The theorems: `pending` is false exactly for a
device held by a capsule, kept after a wipe, or lost, and true for every phase
of a wipe in progress; and for a phase that is not pending, `due` always says
wait, so the timer never acts on a device a capsule holds. Neither fails.
-/

import NonosExtraction.ModHardwareBrokerClaimWipeDueRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_claim_wipe_due_rule

set_option linter.hashCommand false

namespace NonosExtraction.WipePending

/-- The phases a wipe is under way in. -/
def underWay : hardware.broker.claim.wipe.phase_rule.Phase → Bool
  | .Held | .Kept | .Lost _ => false
  | _ => true

/-- **Pending exactly while a wipe is under way.** -/
theorem pending_is_under_way (p : hardware.broker.claim.wipe.phase_rule.Phase) :
    hardware.broker.claim.wipe.due_rule.pending p = ok (underWay p) := by
  unfold hardware.broker.claim.wipe.due_rule.pending
  cases p <;> rfl

/-- **A phase that is not pending only waits.** -/
theorem not_pending_waits (p : hardware.broker.claim.wipe.phase_rule.Phase) (now : Std.U64)
    (h : underWay p = false) :
    hardware.broker.claim.wipe.due_rule.due p now = ok .Wait := by
  unfold hardware.broker.claim.wipe.due_rule.due
  cases p <;> simp_all [underWay]

#print axioms NonosExtraction.WipePending.pending_is_under_way
#print axioms NonosExtraction.WipePending.not_pending_waits

end NonosExtraction.WipePending
