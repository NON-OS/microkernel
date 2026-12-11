/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the soft-off sleep types read two ways compare, on the extracted code of
`src/hardware/broker/acpi/sleep_request.rs`.

The S5 sleep-type pair is read once from the constant package of the DSDT and again
by the AML interpreter; the broker reports when they disagree. The theorems:
with no constant reading the answer is None; with one, it is Same exactly when
the two pairs are equal, and otherwise Differed carrying the constant
reading as it was.
-/

import NonosExtraction.ModHardwareBrokerAcpiSleepRequest.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_sleep_request

set_option linter.hashCommand false

namespace NonosExtraction.SleepRequestCompare

open hardware.broker.acpi.sleep_request

theorem first_request (now : Std.U8 × Std.U8) :
    hardware.broker.acpi.sleep_request.compare none now = ok .None := rfl

/-- **Same exactly when equal; otherwise the earlier pair.** -/
theorem compare_some (a b : Std.U8) (now : Std.U8 × Std.U8) :
    hardware.broker.acpi.sleep_request.compare (some (a, b)) now =
      ok (if (a, b) = now then .Same else .Differed a b) := by
  obtain ⟨c, d⟩ := now
  unfold hardware.broker.acpi.sleep_request.compare
  simp only [Pair.Insts.CoreCmpPartialEqPair.eq, bind_tc_ok]
  by_cases h1 : a = c <;> by_cases h2 : b = d <;> simp [h1, h2]

#print axioms NonosExtraction.SleepRequestCompare.first_request
#print axioms NonosExtraction.SleepRequestCompare.compare_some

end NonosExtraction.SleepRequestCompare
