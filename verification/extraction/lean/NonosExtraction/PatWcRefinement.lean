/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Write-combining in the PAT, on the extracted code of
`src/arch/x86_64/pat/value.rs`.

The page attribute table is eight one-byte memory types. `with_wc` gives
entry 1 the write-combining type (1) for the framebuffer. The theorem: the
result byte 1 is exactly 1, and every other bit is that of the old table, so no
the memory type changes of other entry. It never fails.
-/

import NonosExtraction.PatValue
import NonosExtraction.Bits
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_x_pat_value

set_option linter.hashCommand false

namespace NonosExtraction.PatWc

/-- **Entry 1 becomes write-combining; nothing else changes.** -/
theorem with_wc_sets_entry_one (pat : Std.U64) :
    ∃ r, value.with_wc pat = ok r ∧ ∀ j,
      r.val.testBit j = if 8 ≤ j ∧ j < 16 then decide (j = 8) else pat.val.testBit j := by
  refine ⟨pat &&& ~~~65280#u64 ||| 256#u64, ?_, fun j => ?_⟩
  · unfold value.with_wc; simp only [value.WC_INDEX, value.MT_WC]; rfl
  · have hmask : (65280 : Nat).testBit j = decide (8 ≤ j ∧ j < 16) := by
      by_cases hj : j < 16
      · interval_cases j <;> decide
      · rw [Nat.testBit_eq_false_of_lt (lt_of_lt_of_le (by norm_num : (65280 : Nat) < 2 ^ 16)
          (Nat.pow_le_pow_right (by norm_num) (by omega)))]
        simp; omega
    rw [UScalar.val_or, Nat.testBit_or, UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not,
      show (256#u64 : Std.U64).val = 2 ^ 8 from rfl, Nat.testBit_two_pow,
      show (65280#u64 : Std.U64).val = 65280 from rfl, hmask]
    by_cases hb : 8 ≤ j ∧ j < 16
    · have : j < 64 := by omega
      simp [hb, this, UScalarTy.numBits, eq_comm]
    · rw [if_neg hb]
      by_cases hj : j < 64
      · have h8 : ¬ (8 = j) := by omega
        simp [hb, hj, h8, UScalarTy.numBits]
      · rw [Bits.testBit_val_high pat j (by simp [UScalarTy.numBits]; omega)]
        have h8 : ¬ (8 = j) := by omega
        simp [h8]

#print axioms NonosExtraction.PatWc.with_wc_sets_entry_one

end NonosExtraction.PatWc
