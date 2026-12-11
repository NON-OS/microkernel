/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The VT-d interrupt remapping table address, on the extracted code of
`src/arch/x86_64/iommu/regs/offsets/remap.rs`.

The IRTA register names the page of the remapping table, whether x2APIC destination
IDs are used (EIME, bit 11), and the table size as a power of two (bits 0 to 3,
2^(s+1) entries). The theorems: `irta_value` keeps the table page address
(bits 12 and up), sets EIME exactly when asked, writes size field 7, and leaves
every other bit clear; and reading it back with `irta_entries` gives the 256
entries the kernel allocates. Neither fails.
-/

import NonosExtraction.OffsetsRemap
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_x_offsets_remap

set_option linter.hashCommand false

namespace NonosExtraction.RemapIrta

private theorem eime : remap.IRTA_EIME = ok 2048#u64 := by unfold remap.IRTA_EIME; rfl

/-- **The IRTA value, bit by bit.** -/
theorem irta_value_bits (t : Std.U64) (x2apic : Bool) :
    ∃ r, remap.irta_value t x2apic = ok r ∧ ∀ i,
      r.val.testBit i = ((decide (12 ≤ i) && t.val.testBit i) || (x2apic && decide (i = 11)) ||
        decide (i < 3)) := by
  have hs : remap.IRTA_SIZE_256.val = 7 := by unfold remap.IRTA_SIZE_256; rfl
  let e : Std.U64 := if x2apic then 2048#u64 else 0#u64
  refine ⟨t &&& ~~~4095#u64 ||| e ||| remap.IRTA_SIZE_256, ?_, fun i => ?_⟩
  · unfold remap.irta_value
    cases x2apic <;> simp [eime, lift, e]
  · rw [UScalar.val_or, UScalar.val_or, Nat.testBit_or, Nat.testBit_or, UScalar.val_and,
      Nat.testBit_and, Bits.testBit_val_not, hs,
      show (4095#u64 : Std.U64).val = 2 ^ 12 - 1 from rfl, Nat.testBit_two_pow_sub_one]
    have he : e.val.testBit i = (x2apic && decide (i = 11)) := by
      cases x2apic
      · simp [e]
      · show (2048#u64 : Std.U64).val.testBit i = _
        rw [show (2048#u64 : Std.U64).val = 2 ^ 11 from rfl, Nat.testBit_two_pow]
        simp [eq_comm]
    rw [he]
    have h7 : (7 : Nat).testBit i = decide (i < 3) := by
      rw [show (7 : Nat) = 2 ^ 3 - 1 from rfl, Nat.testBit_two_pow_sub_one]
    rw [h7]
    by_cases h64 : i < 64
    · by_cases h12 : 12 ≤ i
      · simp [h64, h12, UScalarTy.numBits, show ¬ i < 12 by omega]
      · simp [h12, show i < 12 by omega]
    · rw [Bits.testBit_val_high t i (by simp [UScalarTy.numBits]; omega)]
      simp [show ¬ i = 11 by omega, show ¬ i < 3 by omega]

/-- **Read back, the size field names 256 entries.** -/
theorem irta_names_256_entries (t : Std.U64) (x2apic : Bool) :
    ∃ r, remap.irta_value t x2apic = ok r ∧ remap.irta_entries r = ok 256#u32 := by
  obtain ⟨r, hr, hb⟩ := irta_value_bits t x2apic
  refine ⟨r, hr, ?_⟩
  have hlow : (r &&& 15#u64) = 7#u64 := by
    apply UScalar.eq_of_val_eq
    rw [Bits.land_low_mask r _ 4 rfl]
    apply Nat.eq_of_testBit_eq; intro i
    rw [Nat.testBit_mod_two_pow, hb, show ((7#u64 : Std.U64).val) = 2 ^ 3 - 1 from rfl,
      Nat.testBit_two_pow_sub_one]
    by_cases h : i < 3
    · simp [h, show i < 4 by omega, show ¬ 12 ≤ i by omega]
    · by_cases h3 : i = 3
      · subst h3; simp
      · simp [h, show ¬ i < 4 by omega]
  unfold remap.irta_entries
  simp only [lift, bind_tc_ok, hlow]
  rfl

#print axioms NonosExtraction.RemapIrta.irta_value_bits
#print axioms NonosExtraction.RemapIrta.irta_names_256_entries

end NonosExtraction.RemapIrta
