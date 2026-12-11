/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The range a VT-d mapping accepts, on the extracted code of
`src/arch/x86_64/iommu/mapping/validate_range.rs`.

When `validate_range` accepts `(iova, size)` and returns `n`, the size is not
zero, the IOVA and the size are both 4 KiB aligned, `iova + size` does not
wrap past 2^64, and `n` pages of 4 KiB are exactly the size. So a mapping the
IOMMU code builds from it never wraps to low addresses and never covers a
partial page.
-/

import NonosExtraction.ModArchX8664IommuMappingValidateRange.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_mapping_validate_range

set_option linter.hashCommand false

namespace NonosExtraction.IommuValidateRange

private theorem page4k : arch.x86_64.iommu.types.limits.PAGE_SIZE_4K = ok 4096#usize := by
  simp only [arch.x86_64.iommu.types.limits.PAGE_SIZE_4K,
    arch.x86_64.iommu.types.limits.PAGE_SHIFT_4K]
  have hw : 12 < UScalarTy.Usize.numBits := by
    simp [UScalarTy.numBits]; have := System.Platform.numBits_eq; omega
  obtain ⟨z, hz, hv, -⟩ := WP.spec_imp_exists
    (UScalar.ShiftLeft_spec (1#usize) (12#u32) _ (by simpa using hw) rfl)
  rw [hz]
  congr 1
  apply UScalar.eq_of_val_eq
  rw [hv]
  have hs : (4096 : Nat) < UScalar.size .Usize := by
    rw [UScalar.size_UScalarTyUsize, Usize.size]
    have : Usize.numBits = UScalarTy.Usize.numBits := by rw [Usize.numBits]
    rw [this]
    exact Nat.lt_of_lt_of_le (by decide : 4096 < 2 ^ 13) (Nat.pow_le_pow_right (by decide) hw)
  rw [show (1#usize : Std.Usize).val = 1 from rfl, show (12#u32 : Std.U32).val = 12 from rfl,
    Nat.shiftLeft_eq, one_mul, Nat.mod_eq_of_lt (by simpa using hs)]
  rfl

theorem accepted_range_is_aligned_and_in_bounds (iova : Std.U64) (size n : Std.Usize)
    (h : arch.x86_64.iommu.mapping.validate_range.validate_range iova size = ok (.Ok n)) :
    size.val ≠ 0 ∧ iova.val % 4096 = 0 ∧ size.val % 4096 = 0 ∧
      iova.val + size.val < 2 ^ 64 ∧ n.val * 4096 = size.val := by
  unfold arch.x86_64.iommu.mapping.validate_range.validate_range at h
  rw [page4k] at h
  simp only [bind_tc_ok, lift] at h
  have hc : UScalar.cast UScalarTy.U64 4096#usize - 1#u64 = ok 4095#u64 := by
    have : UScalar.cast UScalarTy.U64 4096#usize = 4096#u64 := by
      apply UScalar.eq_of_val_eq; rw [UScalar.cast_val_eq]; rfl
    rw [this]; rfl
  rw [hc] at h
  simp only [bind_tc_ok] at h
  have hsv : (UScalar.cast UScalarTy.U64 size).val = size.val := by
    rw [UScalar.cast_val_eq]
    first
    | rfl
    | (have : size.val < 2 ^ UScalarTy.Usize.numBits := size.bv.isLt
       have hw : UScalarTy.Usize.numBits ≤ 64 := by
         rcases System.Platform.numBits_eq with h | h <;> simp [UScalarTy.numBits, h]
       exact Nat.mod_eq_of_lt (Nat.lt_of_lt_of_le this (Nat.pow_le_pow_right (by decide) hw)))
  have hm : ∀ x : Std.U64, (x &&& 4095#u64).val = x.val % 4096 :=
    fun x => Bits.land_low_mask x 4095#u64 12 rfl
  split at h
  · cases h
  rename_i hs0
  have hs : size.val ≠ 0 := fun e => hs0 (UScalar.eq_of_val_eq (by simpa using e))
  split at h
  · cases h
  rename_i ha
  have ha' : iova.val % 4096 = 0 := by
    rw [← hm]; simp only [bne_iff_ne, ne_eq, not_not] at ha; rw [ha]; rfl
  split at h
  · cases h
  rename_i hz
  have hz' : size.val % 4096 = 0 := by
    rw [← hsv, ← hm]; simp only [bne_iff_ne, ne_eq, not_not] at hz; rw [hz]; rfl
  have hadd := U64.checked_add_bv_spec iova (UScalar.cast UScalarTy.U64 size)
  cases hca : U64.checked_add iova (UScalar.cast UScalarTy.U64 size) with
  | none =>
    rw [hca] at h
    simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual] at h
  | some e =>
    rw [hca] at hadd h
    obtain ⟨hle, -, -⟩ := hadd
    rw [hsv, U64.max_eq] at hle
    simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      bind_tc_ok] at h
    obtain ⟨q, hq, hqv⟩ := WP.spec_imp_exists (Usize.div_spec size (y := 4096#usize) (by simp))
    rw [hq] at h
    simp only [bind_tc_ok, ok.injEq, core.result.Result.Ok.injEq] at h
    subst h
    refine ⟨hs, ha', hz', by omega, ?_⟩
    rw [hqv]; simp; omega

#print axioms NonosExtraction.IommuValidateRange.accepted_range_is_aligned_and_in_bounds

end NonosExtraction.IommuValidateRange
