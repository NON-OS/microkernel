/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The hex digit an AML scan writes, on the extracted code of
`src/arch/x86_64/acpi/aml/scan.rs`.

An EISA ID is expanded to its text form one nibble at a time, and the device
it names is then matched against the drivers' ID strings. The theorems:
`hex_digit` looks only at the low four bits, never fails, and writes the
uppercase ASCII digit for them, '0' to '9' and then 'A' to 'F'; two different
nibbles never give the same digit, so the expansion cannot make two IDs look
alike.
-/

import NonosExtraction.ModArchX8664AcpiAmlScan.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_acpi_aml_scan

set_option linter.hashCommand false

namespace NonosExtraction.AmlHexDigit

/-- The ASCII code of the uppercase hex digit for `n < 16`. -/
def digit (n : Nat) : Nat := if n < 10 then 48 + n else 55 + n

/-- **The digit for the low nibble.** -/
theorem hex_digit_is_digit (nibble : Std.U8) :
    ∃ r, arch.x86_64.acpi.aml.scan.hex_digit nibble = ok r ∧ r.val = digit (nibble.val % 16) := by
  have hn : (nibble &&& 15#u8).val = nibble.val % 16 := Bits.land_low_mask nibble _ 4 rfl
  have hlt : nibble.val % 16 < 16 := Nat.mod_lt _ (by decide)
  have hmax : UScalar.max .U8 = 255 := by rw [UScalar.max_UScalarTy_U8_eq, U8.max_eq]
  unfold arch.x86_64.acpi.aml.scan.hex_digit digit
  simp only [lift, bind_tc_ok]
  by_cases h : nibble &&& 15#u8 < 10#u8
  · have hv : nibble.val % 16 < 10 := by
      have := (UScalar.lt_equiv _ _).1 h; rw [hn] at this; simpa using this
    obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := 48#u8) (y := nibble &&& 15#u8) (by rw [hmax, hn]; simp; omega))
    refine ⟨r, by simp only [h, if_true]; exact hr, ?_⟩
    rw [hrv, hn, if_pos hv]; rfl
  · have hv : ¬ nibble.val % 16 < 10 := fun e => h ((UScalar.lt_equiv _ _).2 (by
      rw [hn]; simpa using e))
    obtain ⟨i, hi, hiv, -⟩ := WP.spec_imp_exists
      (UScalar.sub_spec (x := nibble &&& 15#u8) (y := 10#u8) (by rw [hn]; simp; omega))
    obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := 65#u8) (y := i) (by rw [hmax, hiv, hn]; simp; omega))
    refine ⟨r, by simp only [h, if_false, hi, bind_tc_ok]; exact hr, ?_⟩
    rw [hrv, hiv, hn, if_neg hv]; simp; omega

/-- The digit is an uppercase hex character. -/
theorem digit_is_hex (n : Nat) (h : n < 16) :
    (48 ≤ digit n ∧ digit n ≤ 57) ∨ (65 ≤ digit n ∧ digit n ≤ 70) := by
  unfold digit; split <;> omega

/-- **Different nibbles give different digits.** -/
theorem digit_injective (a b : Nat) (ha : a < 16) (hb : b < 16)
    (h : digit a = digit b) : a = b := by
  unfold digit at h; split at h <;> split at h <;> omega

#print axioms NonosExtraction.AmlHexDigit.hex_digit_is_digit
#print axioms NonosExtraction.AmlHexDigit.digit_is_hex
#print axioms NonosExtraction.AmlHexDigit.digit_injective

end NonosExtraction.AmlHexDigit
