/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How deep an AMD-Vi unit walks page tables, on the extracted code of
`src/arch/x86_64/iommu/amd_vi/efr.rs`.

The HATS field of the extended feature register (bits 10 and 11) gives the most
page-table levels the unit walks: 4, 5 or 6, with the fourth value reserved.

- `hats_levels` reads that field: 4 plus the field, or none when reserved.
- `walks` admits a depth exactly when the field is not reserved and the depth
  is at most that many levels, so the kernel never builds a table the unit
  cannot walk.
-/

import NonosExtraction.ModArchX8664IommuAmdViEfr.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_amd_vi_efr

set_option linter.hashCommand false

namespace NonosExtraction.AmdViHats

/-- The HATS field of `efr`. -/
def hats (efr : Nat) : Nat := efr / 1024 % 4

private theorem field (efr : Std.U64) :
    ∃ f : Std.U64, (efr >>> 10#i32 : Result Std.U64) >>= (fun i => ok (i &&& 3#u64)) = ok f ∧
      f.val = hats efr.val := by
  obtain ⟨i, hi, hiv, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_IScalar_spec efr 10#i32 (by decide) (by decide))
  rw [show (10#i32 : Std.I32).toNat = 10 from rfl, Nat.shiftRight_eq_div_pow] at hiv
  refine ⟨i &&& 3#u64, by rw [hi]; rfl, ?_⟩
  rw [Bits.land_low_mask i _ 2 rfl, hiv]; rfl

/-- **The levels the unit walks.** -/
theorem hats_levels_reads_the_field (efr : Std.U64) :
    ∃ o, arch.x86_64.iommu.amd_vi.efr.hats_levels efr = ok o ∧
      o.map (·.val) = (if hats efr.val < 3 then some (hats efr.val + 4) else none) := by
  obtain ⟨f, hf, hfv⟩ := field efr
  have hlt : f.val < 4 := by rw [hfv]; exact Nat.mod_lt _ (by decide)
  unfold arch.x86_64.iommu.amd_vi.efr.hats_levels
  simp only [lift, bind_tc_ok] at hf ⊢
  obtain ⟨i, hi, -, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_IScalar_spec efr 10#i32 (by decide) (by decide))
  rw [hi] at hf ⊢
  simp only [bind_tc_ok] at hf ⊢
  cases hf
  rw [← hfv]
  split
  · rename_i h; exact ⟨_, rfl, by rw [h]; rfl⟩
  · rename_i h; exact ⟨_, rfl, by rw [h]; rfl⟩
  · rename_i h; exact ⟨_, rfl, by rw [h]; rfl⟩
  · rename_i n0 n1 n2
    have v0 : (i &&& 3#u64).val ≠ 0 := fun e => n0 (UScalar.eq_of_val_eq e)
    have v1 : (i &&& 3#u64).val ≠ 1 := fun e => n1 (UScalar.eq_of_val_eq e)
    have v2 : (i &&& 3#u64).val ≠ 2 := fun e => n2 (UScalar.eq_of_val_eq e)
    refine ⟨none, rfl, ?_⟩
    rw [if_neg (by omega)]; rfl

/-- **A depth is walked exactly when the unit supports that many levels.** -/
theorem walks_is_the_rule (efr : Std.U64) (levels : Std.U8) :
    arch.x86_64.iommu.amd_vi.efr.walks efr levels =
      ok (decide (hats efr.val < 3 ∧ levels.val ≤ hats efr.val + 4)) := by
  obtain ⟨o, ho, hv⟩ := hats_levels_reads_the_field efr
  unfold arch.x86_64.iommu.amd_vi.efr.walks
  rw [ho]; simp only [bind_tc_ok]
  cases o with
  | none =>
    simp only [Option.map_none] at hv
    split at hv
    · cases hv
    · rename_i h; simp [h]
  | some most =>
    simp only [Option.map_some] at hv
    split at hv
    · rename_i h
      have hv' := Option.some.inj hv
      show ok (decide (levels ≤ most)) = _
      congr 1
      apply decide_eq_decide.2
      rw [UScalar.le_equiv]
      have : most.val = hats efr.val + 4 := hv'
      constructor
      · intro hl; exact ⟨h, by omega⟩
      · intro hl; omega
    · cases hv

#print axioms NonosExtraction.AmdViHats.hats_levels_reads_the_field
#print axioms NonosExtraction.AmdViHats.walks_is_the_rule

end NonosExtraction.AmdViHats
