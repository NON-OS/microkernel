/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When an IPC message was enqueued, on the uptime clock, on the extracted code of
`src/syscall/microkernel/ipc/enqueued_at.rs`.

A message carries a stamp from one clock, and the receiver wants the uptime at
which it was sent. `enqueued_uptime` reads both clocks together and steps back
by the age of the stamp. The theorems: the result is the uptime now less the age,
clamped at zero; it is never later than now; and a stamp from the future (a
clock that went back) gives now rather than a wrapped value. It never fails.
-/

import NonosExtraction.IpcEnqueuedAt

open Aeneas Aeneas.Std Result
open nonos_x_ipc_enqueued_at

set_option linter.hashCommand false

namespace NonosExtraction.IpcEnqueuedUptime

private theorem sat_sub (x y : Std.U64) : (core.num.U64.saturating_sub x y).val = x.val - y.val := by
  show (BitVec.ofNat _ (Max.max 0 (x.val - y.val))).toNat = _
  rw [BitVec.toNat_ofNat, Nat.max_def]
  simp only [Nat.zero_le, if_true]
  have := x.bv.isLt
  apply Nat.mod_eq_of_lt
  exact lt_of_le_of_lt (Nat.sub_le _ _) this

/-- **The uptime now less the age of the stamp, never in the future.** -/
theorem enqueued_uptime_steps_back (uptime stampNow stamped : Std.U64) :
    ∃ r, enqueued_at.enqueued_uptime uptime stampNow stamped = ok r ∧
      r.val = uptime.val - (stampNow.val - stamped.val) ∧ r.val ≤ uptime.val ∧
      (stampNow.val ≤ stamped.val → r.val = uptime.val) := by
  refine ⟨core.num.U64.saturating_sub uptime (core.num.U64.saturating_sub stampNow stamped),
    rfl, ?_, ?_, ?_⟩
  · rw [sat_sub, sat_sub]
  · rw [sat_sub]; omega
  · intro h; rw [sat_sub, sat_sub]; omega

#print axioms NonosExtraction.IpcEnqueuedUptime.enqueued_uptime_steps_back

end NonosExtraction.IpcEnqueuedUptime
