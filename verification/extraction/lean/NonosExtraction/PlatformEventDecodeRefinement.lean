/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which platform events the broker accepts from the ACPI capsule, on the
extracted code of `src/hardware/broker/acpi/platform_event.rs`.

The ACPI capsule reports button presses, lid and thermal changes and the like
as a kind and a value. The theorems: a thermal event is accepted only with a
value inside its 19 defined bits, carried unchanged; and a kind past the nine
the wire defines is never accepted.
-/

import NonosExtraction.ModHardwareBrokerAcpiPlatformEvent.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_platform_event

set_option linter.hashCommand false

namespace NonosExtraction.PlatformEventDecode

/-- **A thermal event is accepted only within its 19 bits.** -/
theorem thermal_within (value : Std.U64) :
    hardware.broker.acpi.platform_event.decode 4#u64 value =
      ok (if value.val < 2 ^ 19 then some (.Thermal value) else none) := by
  have ht : hardware.broker.acpi.platform_event.THERMAL_BITS = ok 524287#u64 := by
    unfold hardware.broker.acpi.platform_event.THERMAL_BITS; rfl
  have hm : (value &&& ~~~524287#u64).val = value.val / 2 ^ 19 * 2 ^ 19 :=
    Bits.land_not_low_mask value _ 19 rfl
  unfold hardware.broker.acpi.platform_event.decode
  split
  all_goals (try (exfalso; rename_i e; revert e; decide))
  all_goals (try (exfalso; rename_i _ _ _ d _ _ _ _ _; exact d rfl))
  simp only [ht, lift, bind_tc_ok]
  by_cases h : value.val < 2 ^ 19
  · have : value &&& ~~~524287#u64 = 0#u64 :=
      UScalar.eq_of_val_eq (by rw [hm, Nat.div_eq_of_lt h]; rfl)
    rw [if_pos this, if_pos h]
  · have : value &&& ~~~524287#u64 ≠ 0#u64 := fun e => by
      have := congrArg UScalar.val e; rw [hm] at this
      have : 1 ≤ value.val / 2 ^ 19 := (Nat.le_div_iff_mul_le (by decide)).2 (by omega)
      simp at *; omega
    rw [if_neg this, if_neg h]

/-- **A kind the wire does not define is never accepted.** -/
theorem unknown_kind (kind value : Std.U64) (h : 9 < kind.val) :
    hardware.broker.acpi.platform_event.decode kind value = ok none := by
  unfold hardware.broker.acpi.platform_event.decode
  split <;> first | rfl | (exfalso; revert h; decide)

#print axioms NonosExtraction.PlatformEventDecode.thermal_within
#print axioms NonosExtraction.PlatformEventDecode.unknown_kind

end NonosExtraction.PlatformEventDecode
