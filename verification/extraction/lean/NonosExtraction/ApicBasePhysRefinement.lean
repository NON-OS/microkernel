/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the register page of the local APIC is, on the extracted code of
`src/arch/x86_64/interrupt/apic/plan.rs`.

IA32_APIC_BASE carries the register page address together with the enable,
x2APIC and bootstrap-processor flags in its low bits. Mapping the MSR value
as it stands would map the page at an address offset by those flags. The
theorem: `base_phys` returns a page-aligned address below 2^52, and it is
the MSR value with the flags and the reserved high bits cleared.
-/

import NonosExtraction.ApicPlan

open Aeneas Aeneas.Std Result
open nonos_x_apic_plan

set_option linter.hashCommand false

namespace NonosExtraction.ApicBasePhys

/-- **The APIC base is the page address of the MSR, flags cleared.** -/
theorem base_phys_page (msr : Std.U64) :
    ∃ b, plan.base_phys msr = ok b ∧ b.val % 4096 = 0 ∧ b.val < 2 ^ 52 ∧
      b.val = msr.val % 2 ^ 52 / 4096 * 4096 := by
  refine ⟨_, rfl, ?_⟩
  have hk : plan.BASE_ADDR_MASK.val = 4503599627366400 := by unfold plan.BASE_ADDR_MASK; rfl
  simp only [UScalar.val_and, hk]
  refine ⟨?_, ?_, ?_⟩
  · rw [show (4096 : Nat) = 2 ^ 12 from rfl, Nat.and_mod_two_pow]; simp
  · exact lt_of_le_of_lt Nat.and_le_right (by decide)
  · apply Nat.eq_of_testBit_eq
    intro i
    have hK : (4503599627366400 : Nat) = (2 ^ 40 - 1) <<< 12 := by decide
    have hd : msr.val % 2 ^ 52 / 4096 * 4096 = (msr.val % 2 ^ 52) >>> 12 <<< 12 := by
      rw [Nat.shiftLeft_eq, Nat.shiftRight_eq_div_pow]
    rw [hd, hK, Nat.testBit_and, Nat.testBit_shiftLeft, Nat.testBit_shiftLeft,
      Nat.testBit_shiftRight, Nat.testBit_mod_two_pow, Nat.testBit_two_pow_sub_one]
    by_cases h1 : 12 ≤ i <;> by_cases h2 : i < 52 <;> simp [h1, h2] <;> omega

#print axioms NonosExtraction.ApicBasePhys.base_phys_page

end NonosExtraction.ApicBasePhys
