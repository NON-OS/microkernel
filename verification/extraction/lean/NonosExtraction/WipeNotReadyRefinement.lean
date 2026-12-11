/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When a function is not back from a reset, on the extracted code of
`src/hardware/broker/claim/wipe/bits_rule.rs`.

After a function level reset the broker reads the ID dword until the function
answers. The vendor field reads 0xFFFF while nothing answers, and 0x0001 is the
value a root port returns for a configuration request retry. The theorem:
`not_ready` is true exactly when the low 16 bits of the ID are one of those
two, so the broker never hands a function back on a retry or a missing answer.
It never fails.
-/

import NonosExtraction.ModHardwareBrokerClaimWipeBitsRule.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_claim_wipe_bits_rule

set_option linter.hashCommand false

namespace NonosExtraction.WipeNotReady

/-- **Not ready exactly while the vendor field reads 0xFFFF or 0x0001.** -/
theorem not_ready_is_the_rule (id : Std.U32) :
    hardware.broker.claim.wipe.bits_rule.not_ready id =
      ok (decide (id.val % 65536 = 0xFFFF ∨ id.val % 65536 = 1)) := by
  have hl : (id &&& 65535#u32).val = id.val % 65536 := Bits.land_low_mask id _ 16 rfl
  unfold hardware.broker.claim.wipe.bits_rule.not_ready
  simp only [lift, bind_tc_ok]
  split
  · rename_i h
    have : id.val % 65536 = 0xFFFF := by rw [← hl, h]; rfl
    simp [this]
  · rename_i h
    have : id.val % 65536 = 1 := by rw [← hl, h]; rfl
    simp [this]
  · rename_i n1 n2
    have v1 : id.val % 65536 ≠ 0xFFFF := fun e => n1 (UScalar.eq_of_val_eq (by rw [hl, e]; rfl))
    have v2 : id.val % 65536 ≠ 1 := fun e => n2 (UScalar.eq_of_val_eq (by rw [hl, e]; rfl))
    simp [v1, v2]

#print axioms NonosExtraction.WipeNotReady.not_ready_is_the_rule

end NonosExtraction.WipeNotReady
