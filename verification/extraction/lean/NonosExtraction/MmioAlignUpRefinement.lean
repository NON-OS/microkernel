/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Rounding an MMIO size up, on the extracted code of
`src/memory/mmio/constants.rs`.

- For a power-of-two alignment whose sum with the value fits, `align_up`
  rounds the value up to the next multiple of the alignment: the result is a
  multiple, no smaller than the value, and less than the value plus the
  alignment.
- An alignment of zero leaves the value as it is.
-/

import NonosExtraction.MmioConstants
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_x_mmio_constants

set_option linter.hashCommand false

namespace NonosExtraction.MmioAlignUp

/-- **A power-of-two alignment rounds up.** -/
theorem align_up_rounds (value align : Std.Usize) (k : Nat) (ha : align.val = 2 ^ k)
    (hfit : value.val + align.val ≤ Usize.max) :
    ∃ r, constants.align_up value align = ok r ∧
      r.val = (value.val + align.val - 1) / align.val * align.val ∧
      r.val % align.val = 0 ∧ value.val ≤ r.val ∧ r.val < value.val + align.val := by
  have hpos : 0 < align.val := by rw [ha]; exact Nat.pow_pos (by decide)
  have hne : align ≠ 0#usize := fun e => by rw [e] at hpos; simp at hpos
  obtain ⟨m, hm, hmv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := align) (y := 1#usize) (by simp; omega))
  simp only [show (1#usize : Std.Usize).val = 1 from rfl] at hmv
  have hz : align &&& m = 0#usize := by
    apply UScalar.eq_of_val_eq
    rw [UScalar.val_and, hmv, ha, Nat.and_two_pow_sub_one_eq_mod, Nat.mod_self]; rfl
  obtain ⟨t, ht, htv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := value) (y := align) (by
      rw [UScalar.max_USize_eq]; exact hfit))
  obtain ⟨u, hu, huv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := t) (y := 1#usize) (by simp; omega))
  simp only [show (1#usize : Std.Usize).val = 1 from rfl] at huv
  have hr : (u &&& ~~~m).val = (value.val + align.val - 1) / align.val * align.val := by
    rw [Bits.land_not_low_mask u m k (by rw [hmv, ha]), huv, htv, ha]
  refine ⟨u &&& ~~~m, ?_, hr, ?_, ?_, ?_⟩
  · unfold constants.align_up
    simp only [hne, if_false, hm, lift, bind_tc_ok, hz, ht, hu]
    simp
  · rw [hr]; exact Nat.mul_mod_left _ _
  · rw [hr]
    have := Nat.lt_div_mul_add (a := value.val + align.val - 1) hpos
    have h2 := Nat.div_add_mod (value.val + align.val - 1) align.val
    have h3 := Nat.mod_lt (value.val + align.val - 1) hpos
    rw [Nat.mul_comm] at h2
    omega
  · rw [hr]
    have := Nat.div_mul_le_self (value.val + align.val - 1) align.val
    omega

/-- An alignment of zero leaves the value. -/
theorem align_up_zero (value : Std.Usize) : constants.align_up value 0#usize = ok value := by
  unfold constants.align_up; simp

#print axioms NonosExtraction.MmioAlignUp.align_up_rounds
#print axioms NonosExtraction.MmioAlignUp.align_up_zero

end NonosExtraction.MmioAlignUp
