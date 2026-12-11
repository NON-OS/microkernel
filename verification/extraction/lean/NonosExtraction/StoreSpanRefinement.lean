/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How much of the store of the loader copy the kernel counts as held, on the extracted
code of `src/hardware/block_device/store_copy/span.rs`.

Every store read is of whole 512-byte sectors, so `held` counts the copy to the
end of the sector its last byte is in. The theorem: for a length that leaves a
sector of room below the top of `usize`, `held` is the length rounded up to
whole sectors, so it covers every byte of the copy and less than one sector
more. `div_ceil` is the definition in `NonosExtraction.Std.External`.
-/

import NonosExtraction.ModHardwareBlockDeviceStoreCopySpan.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_block_device_store_copy_span

set_option linter.hashCommand false

namespace NonosExtraction.StoreSpan

/-- **The copy is held to the end of its last sector.** -/
theorem held_rounds_to_sectors (len : Std.Usize) (h : len.val + 511 ≤ Usize.max) :
    ∃ r, hardware.block_device.store_copy.span.held len = ok r ∧
      r.val = (len.val + 511) / 512 * 512 ∧ r.val % 512 = 0 ∧
      len.val ≤ r.val ∧ r.val < len.val + 512 := by
  have hs : hardware.block_device.store_copy.span.SECTOR.val = 512 := by
    unfold hardware.block_device.store_copy.span.SECTOR; rfl
  have hlt : len.val < 2 ^ UScalarTy.Usize.numBits := len.bv.isLt
  have hq : ((len.val + 511) / 512) < 2 ^ UScalarTy.Usize.numBits := by
    have hpos : 0 < 2 ^ UScalarTy.Usize.numBits := Nat.pos_of_ne_zero (by simp)
    by_cases h0 : len.val = 0
    · rw [h0]; simp
    · have : (len.val + 511) / 512 ≤ len.val := by omega
      omega
  set q : Std.Usize := ⟨BitVec.ofNat _ ((len.val + 511) / 512)⟩ with hqd
  have hqv : q.val = (len.val + 511) / 512 := by
    show (BitVec.ofNat _ _).toNat = _
    rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hq]
  have hdc : core.num.Usize.div_ceil len hardware.block_device.store_copy.span.SECTOR = ok q := by
    simp only [core.num.Usize.div_ceil, NonosExtraction.Std.divCeil, hs]
    simp; rfl
  have hfit : (len.val + 511) / 512 * 512 ≤ len.val + 511 := Nat.div_mul_le_self _ _
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.mul_spec (x := q) (y := hardware.block_device.store_copy.span.SECTOR) (by
      rw [hqv, hs, UScalar.max_USize_eq]; omega))
  rw [hqv, hs] at hrv
  refine ⟨r, ?_, hrv, by rw [hrv]; exact Nat.mul_mod_left _ _, ?_, ?_⟩
  · unfold hardware.block_device.store_copy.span.held
    simp only [hdc, bind_tc_ok, hr]
  · rw [hrv]
    have := Nat.lt_div_mul_add (a := len.val + 511) (show 0 < 512 by decide)
    omega
  · rw [hrv]; omega

#print axioms NonosExtraction.StoreSpan.held_rounds_to_sectors

end NonosExtraction.StoreSpan
