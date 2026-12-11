/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The page-table depth every VT-d unit is programmed with, on the extracted code
of `src/arch/x86_64/iommu/regs/cap/shared.rs`.

Every remapping unit walks the same second-level tables, so the depth chosen
must be one each unit advertises in its SAGAW field, bits 8 to 12 of the
capability register: bit 9 for three levels, 10 for four, 11 for five. A depth
one unit lacks would make that unit misread every table. The theorem: when
`shared_levels` names a depth, there is at least one unit and every unit sets
that the SAGAW bit of depth.
-/

import NonosExtraction.ModArchX8664IommuRegsCapShared.Funs
import NonosExtraction.IommuAllSupportRefinement
import NonosExtraction.Bits
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_regs_cap_shared

set_option linter.hashCommand false

namespace NonosExtraction.IommuSharedLevels

/-- The SAGAW bit of the capability register that advertises a depth. -/
def sagawBit : arch.x86_64.iommu.regs.cap.agaw.AgawLevels → Nat
  | .Three => 9
  | .Four => 10
  | .Five => 11

private theorem sr8 (x : Std.U64) : x >>> 8#i32 = ok ⟨x.bv.ushiftRight 8⟩ := by
  show UScalar.shiftRight_IScalar x 8#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem sl1 : (1#u64 : Std.U64) <<< 1#i32 = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 1⟩ := by
  show UScalar.shiftLeft_IScalar _ 1#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl2 : (1#u64 : Std.U64) <<< 2#i32 = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 2⟩ := by
  show UScalar.shiftLeft_IScalar _ 2#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl3 : (1#u64 : Std.U64) <<< 3#i32 = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 3⟩ := by
  show UScalar.shiftLeft_IScalar _ 3#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sagaw_bit (c : Std.U64) (k : Nat) (hk : k < 5) :
    ((⟨c.bv.ushiftRight 8⟩ : Std.U64) &&& 31#u64).val.testBit k = c.val.testBit (8 + k) := by
  rw [UScalar.val_and, Nat.testBit_and]
  have h31 : (31#u64 : Std.U64).val.testBit k = true := by
    interval_cases k <;> rfl
  rw [h31, Bool.and_true]
  show (c.bv >>> 8).toNat.testBit k = _
  rw [BitVec.toNat_ushiftRight, Nat.testBit_shiftRight, Nat.add_comm]
  rfl

theorem preferred_sets_bit (c : Std.U64) (l : arch.x86_64.iommu.regs.cap.agaw.AgawLevels)
    (h : arch.x86_64.iommu.regs.cap.agaw.preferred_levels c = ok (some l)) :
    c.val.testBit (sagawBit l) = true := by
  unfold arch.x86_64.iommu.regs.cap.agaw.preferred_levels at h
  simp only [sr8, sl1, sl2, sl3, lift, bind_tc_ok,
    Bits.reads_bit _ ⟨(1#u64 : Std.U64).bv.shiftLeft 2⟩ 0#u64 2 rfl rfl,
    Bits.reads_bit _ ⟨(1#u64 : Std.U64).bv.shiftLeft 1⟩ 0#u64 1 rfl rfl,
    Bits.reads_bit _ ⟨(1#u64 : Std.U64).bv.shiftLeft 3⟩ 0#u64 3 rfl rfl,
    sagaw_bit c 2 (by decide), sagaw_bit c 1 (by decide), sagaw_bit c 3 (by decide)] at h
  split_ifs at h with h1 h2 h3 <;> simp only [ok.injEq, Option.some.injEq, reduceCtorEq] at h <;>
    subst h <;> assumption

/-- **A shared depth is one every unit advertises.** -/
theorem shared_levels_supported (caps : Slice Std.U64)
    (l : arch.x86_64.iommu.regs.cap.agaw.AgawLevels)
    (h : arch.x86_64.iommu.regs.cap.shared.shared_levels caps = ok (some l)) :
    caps.val ≠ [] ∧ ∀ w ∈ caps.val, w.val.testBit (sagawBit l) = true := by
  unfold arch.x86_64.iommu.regs.cap.shared.shared_levels at h
  by_cases he : caps.val = []
  · simp [core.slice.Slice.is_empty, he] at h
  refine ⟨he, ?_⟩
  obtain ⟨r, hr, hb⟩ := NonosExtraction.IommuAllSupport.all_support_is_the_and caps
  simp [core.slice.Slice.is_empty, he, hr] at h
  intro w hw
  have hbit := preferred_sets_bit r l h
  rw [hb] at hbit
  simp only [Bool.and_eq_true, List.all_eq_true, decide_eq_true_eq] at hbit
  exact hbit.2 w hw

#print axioms NonosExtraction.IommuSharedLevels.preferred_sets_bit
#print axioms NonosExtraction.IommuSharedLevels.shared_levels_supported

end NonosExtraction.IommuSharedLevels
