/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When a lifecycle transport lock may be taken from its holder, on the extracted
code of `src/services/lifecycle/transport_rule.rs`.

The lock is taken over only from a holder that will never run again, so the
guard on its stack is never dropped behind the back of the new owner. The theorem:
`takes_over` is true exactly for a user holder (pid not 0) that has ended and
is on no CPU. A kernel caller is never taken from, and neither is a holder that
is still running or still on a CPU. It never fails.
-/

import NonosExtraction.LifecycleTransportRule

open Aeneas Aeneas.Std Result
open nonos_x_lifecycle_transport_rule

set_option linter.hashCommand false

namespace NonosExtraction.TransportTakeOver

/-- **Only from an ended user holder that is on no CPU.** -/
theorem takes_over_is_the_rule (pid : Std.U32) (ended onCpu : Bool) :
    transport_rule.takes_over pid ended onCpu =
      ok (decide (pid.val ≠ 0) && ended && !onCpu) := by
  unfold transport_rule.takes_over
  by_cases h : pid = 0#u32
  · simp [h]
  · have : pid.val ≠ 0 := fun e => h (UScalar.eq_of_val_eq (by rw [e]; rfl))
    cases ended <;> cases onCpu <;> simp [h, this]

#print axioms NonosExtraction.TransportTakeOver.takes_over_is_the_rule

end NonosExtraction.TransportTakeOver
