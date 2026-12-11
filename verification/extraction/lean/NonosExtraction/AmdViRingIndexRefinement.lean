/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

AMD-Vi ring and page-table indices, on the extracted code of
`src/arch/x86_64/iommu/amd_vi/regs.rs` and `pte.rs`.

- `ring_offset` is the byte offset of a 16-byte ring entry: the index times 16.
- `ring_index` reads a head or tail register back as an entry index: bits 4
  and up, inside the 256-entry ring whatever the register holds.
- `index` picks the 9-bit slot an I/O virtual address uses at page-table level
  1 to 4: the address shifted past its 4 KiB offset and the lower levels, below
  512.
None of them fails.
-/

import NonosExtraction.AmdViRegs
import NonosExtraction.AmdViPte
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_x_amd_vi_regs nonos_x_amd_vi_pte

set_option linter.hashCommand false

namespace NonosExtraction.AmdViRingIndex

theorem ring_offset_is_sixteen_bytes (index : Std.U16) :
    ∃ r, regs.ring_offset index = ok r ∧ r.val = index.val * 16 := by
  have hlt : index.val < 2 ^ 16 := index.bv.isLt
  have hc : (UScalar.cast .U64 index).val = index.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
  obtain ⟨r, hr, hrv, -⟩ := WP.spec_imp_exists
    (U64.ShiftLeft_IScalar_spec (UScalar.cast .U64 index) 4#i32 (by decide) (by decide))
  refine ⟨r, by unfold regs.ring_offset; simp only [lift, bind_tc_ok, hr], ?_⟩
  have e : (4#i32 : Std.I32).toNat = 4 := rfl
  rw [hrv, e, hc, Nat.shiftLeft_eq]
  have h64 : U64.size = 2 ^ 64 := by rw [Std.U64.size_def, Std.U64.numBits_def]; rfl
  rw [h64]; apply Nat.mod_eq_of_lt; omega

theorem ring_index_in_ring (register : Std.U64) :
    ∃ r, regs.ring_index register = ok r ∧
      r.val = register.val / 16 % 32768 % 256 ∧ r.val < 256 := by
  obtain ⟨i, hi, hiv, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_IScalar_spec register 4#i32 (by decide) (by decide))
  have e : (4#i32 : Std.I32).toNat = 4 := rfl
  rw [e, Nat.shiftRight_eq_div_pow] at hiv
  have hm : (i &&& 32767#u64).val = i.val % 2 ^ 15 := Bits.land_low_mask i _ 15 rfl
  have hc : (UScalar.cast .U16 (i &&& 32767#u64)).val = register.val / 16 % 32768 := by
    rw [UScalar.cast_val_eq, hm, hiv]
    apply Nat.mod_eq_of_lt
    have := Nat.mod_lt (register.val / 2 ^ 4) (show 0 < 2 ^ 15 by decide)
    simp only [UScalarTy.numBits]; omega
  have hR : regs.RING_ENTRIES.val = 256 := by unfold regs.RING_ENTRIES; rfl
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.rem_spec (UScalar.cast .U16 (i &&& 32767#u64)) (y := regs.RING_ENTRIES)
      (by rw [hR]; decide))
  refine ⟨r, by unfold regs.ring_index; simp only [hi, lift, bind_tc_ok, hr], ?_, ?_⟩
  · rw [hrv, hc, hR]
  · rw [hrv, hR]; exact Nat.mod_lt _ (by decide)

/-- **The slot an I/O address uses at a level.** -/
theorem index_is_the_slot (iova : Std.U64) (level : Std.U8) (h1 : 1 ≤ level.val)
    (h4 : level.val ≤ 4) :
    ∃ r, pte.index iova level = ok r ∧
      r.val = iova.val / 2 ^ (12 + 9 * (level.val - 1)) % 512 ∧ r.val < 512 := by
  have hc : (UScalar.cast .U32 level).val = level.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
  obtain ⟨a, ha, hav, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := UScalar.cast .U32 level) (y := 1#u32) (by rw [hc]; simpa using h1))
  rw [hc] at hav; simp only [show (1#u32 : Std.U32).val = 1 from rfl] at hav
  have e32 : UScalar.max .U32 = 4294967295 := by rw [UScalar.max_UScalarTy_U32_eq, U32.max_eq]
  obtain ⟨b, hb, hbv⟩ := WP.spec_imp_exists
    (UScalar.mul_spec (x := 9#u32) (y := a) (by rw [e32, hav]; simp; omega))
  obtain ⟨c, hc', hcv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := 12#u32) (y := b) (by rw [e32, hbv, hav]; simp; omega))
  simp only [show (9#u32 : Std.U32).val = 9 from rfl, show (12#u32 : Std.U32).val = 12 from rfl]
    at hbv hcv
  have hcv' : c.val = 12 + 9 * (level.val - 1) := by rw [hcv, hbv, hav]
  obtain ⟨d, hd, hdv, -⟩ := WP.spec_imp_exists
    (UScalar.ShiftRight_spec iova c (by rw [hcv']; simp [UScalarTy.numBits]; omega))
  rw [hcv', Nat.shiftRight_eq_div_pow] at hdv
  have hm : (d &&& 511#u64).val = d.val % 2 ^ 9 := Bits.land_low_mask d _ 9 rfl
  have hlt : (d &&& 511#u64).val < 512 := by rw [hm]; exact Nat.mod_lt _ (by decide)
  have hbits : 2 ^ 9 ≤ 2 ^ UScalarTy.Usize.numBits := by
    apply Nat.pow_le_pow_right (by decide)
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*]
  refine ⟨UScalar.cast .Usize (d &&& 511#u64), ?_, ?_, ?_⟩
  · unfold pte.index; simp only [lift, bind_tc_ok, ha, hb, hc', hd]
  · rw [UScalar.cast_val_eq, Nat.mod_eq_of_lt (by omega), hm, hdv]; rfl
  · rw [UScalar.cast_val_eq, Nat.mod_eq_of_lt (by omega)]; exact hlt

#print axioms NonosExtraction.AmdViRingIndex.ring_offset_is_sixteen_bytes
#print axioms NonosExtraction.AmdViRingIndex.ring_index_in_ring
#print axioms NonosExtraction.AmdViRingIndex.index_is_the_slot

end NonosExtraction.AmdViRingIndex
