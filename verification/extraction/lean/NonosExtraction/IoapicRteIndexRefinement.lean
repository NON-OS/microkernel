/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The interrupt table index a remappable I/O APIC entry carries, on the extracted
code of `src/arch/x86_64/iommu/remap/ioapic_rte.rs`.

Under interrupt remapping an I/O APIC line names an entry of the remapping
table rather than a CPU, its 16-bit index split across bits 49 to 63 and bit
11 of the redirection entry. An index written in one place and read back from
another would deliver the line through someone else table entry. The
theorem: whatever the vector and line settings, the entry `remappable_rte`
builds is in remappable format and `rte_index` reads back exactly the index
it was built with.
-/

import NonosExtraction.ModArchX8664IommuRemapIoapicRte.Funs
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_remap_ioapic_rte

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.IoapicRteIndex

private theorem sl11 (x : Std.U64) : x <<< 11#i32 = ok ⟨x.bv.shiftLeft 11⟩ := by
  show UScalar.shiftLeft_IScalar x 11#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl13 (x : Std.U64) : x <<< 13#i32 = ok ⟨x.bv.shiftLeft 13⟩ := by
  show UScalar.shiftLeft_IScalar x 13#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl15 (x : Std.U64) : x <<< 15#i32 = ok ⟨x.bv.shiftLeft 15⟩ := by
  show UScalar.shiftLeft_IScalar x 15#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl16 (x : Std.U64) : x <<< 16#i32 = ok ⟨x.bv.shiftLeft 16⟩ := by
  show UScalar.shiftLeft_IScalar x 16#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl48 (x : Std.U64) : x <<< 48#i32 = ok ⟨x.bv.shiftLeft 48⟩ := by
  show UScalar.shiftLeft_IScalar x 48#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl49 (x : Std.U64) : x <<< 49#i32 = ok ⟨x.bv.shiftLeft 49⟩ := by
  show UScalar.shiftLeft_IScalar x 49#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sr11 (x : Std.U64) : x >>> 11#i32 = ok ⟨x.bv.ushiftRight 11⟩ := by
  show UScalar.shiftRight_IScalar x 11#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem sr15 (x : Std.U64) : x >>> 15#i32 = ok ⟨x.bv.ushiftRight 15⟩ := by
  show UScalar.shiftRight_IScalar x 15#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem sr49 (x : Std.U64) : x >>> 49#i32 = ok ⟨x.bv.ushiftRight 49⟩ := by
  show UScalar.shiftRight_IScalar x 49#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem bits (I : BitVec 16) (V : BitVec 8) (p t m E : BitVec 64)
    (hE : E = 1#64 <<< 48 ||| (I.setWidth 64 &&& 32767#64) <<< 49 |||
      ((I.setWidth 64 >>> 15) &&& 1#64) <<< 11 ||| p ||| t ||| m ||| V.setWidth 64)
    (hp : ∀ j, (j = 11 ∨ 49 ≤ j) → p.getLsbD j = false)
    (ht : ∀ j, (j = 11 ∨ 49 ≤ j) → t.getLsbD j = false)
    (hm : ∀ j, (j = 11 ∨ 49 ≤ j) → m.getLsbD j = false) :
    ((E >>> 49 &&& 32767#64) ||| ((E >>> 11) &&& 1#64) <<< 15).setWidth 16 = I := by
  subst hE
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_setWidth, BitVec.getLsbD_or, BitVec.getLsbD_and,
    BitVec.getLsbD_shiftLeft, BitVec.getLsbD_ushiftRight, hp (49 + i) (Or.inr (by omega)), ht (49 + i) (Or.inr (by omega)),
    hm (49 + i) (Or.inr (by omega))]
  interval_cases i <;> simp_all

private theorem flag (x : BitVec 64) (n : Nat) (hn : n < 49 ∧ n ≠ 11)
    (hx : x = 0#64 ∨ x = 1#64 <<< n) :
    ∀ j, (j = 11 ∨ 49 ≤ j) → x.getLsbD j = false := by
  intro j hj
  rcases hx with rfl | rfl
  · simp
  · simp only [BitVec.getLsbD_shiftLeft]
    rcases hj with rfl | hj
    · simp; omega
    · simp; omega

/-- **The index read back from a remappable entry is the index it was built with.** -/
theorem rte_index_of_remappable_rte (index : Std.U16) (vector : Std.U8)
    (line : arch.x86_64.iommu.remap.ioapic_rte.Line) :
    ∃ e, arch.x86_64.iommu.remap.ioapic_rte.remappable_rte index vector line = ok e ∧
      arch.x86_64.iommu.remap.ioapic_rte.rte_index e = ok (some index) := by
  unfold arch.x86_64.iommu.remap.ioapic_rte.remappable_rte
    arch.x86_64.iommu.remap.ioapic_rte.REMAPPABLE arch.x86_64.iommu.remap.ioapic_rte.POLARITY_LOW
    arch.x86_64.iommu.remap.ioapic_rte.TRIGGER_LEVEL arch.x86_64.iommu.remap.ioapic_rte.MASKED
  obtain ⟨level, low, masked⟩ := line
  have key : ∀ e : Std.U64, (e.bv &&& 1#64 <<< 48) ≠ 0#64 →
      (((e.bv >>> 49 &&& 0x7FFF#64) ||| (((e.bv >>> 11) &&& 1#64) <<< 15)).setWidth 16 = index.bv) →
      arch.x86_64.iommu.remap.ioapic_rte.rte_index e = ok (some index) := by
    intro e hz hb
    unfold arch.x86_64.iommu.remap.ioapic_rte.rte_index arch.x86_64.iommu.remap.ioapic_rte.REMAPPABLE
    simp only [sl48, sr49, sr11, sl15, lift, bind_tc_ok]
    rw [if_neg (fun h => hz (congrArg UScalar.bv h))]
    obtain ⟨ib⟩ := index
    simp only [ok.injEq, Option.some.injEq]
    exact congrArg UScalar.mk hb
  cases level <;> cases low <;> cases masked <;>
    simp only [sl11, sl13, sl15, sl16, sl48, sl49, sr15, lift, bind_tc_ok, if_true, if_false,
      Bool.false_eq_true] <;>
    refine ⟨_, rfl, key _ ?_ ?_⟩
  all_goals (first | (intro hz; have := congrArg (fun b : BitVec 64 => b.getLsbD 48) hz; simp at this) | skip)
  all_goals
    refine bits index.bv vector.bv _ _ _ _ rfl
      (flag _ 13 (by decide) ?_) (flag _ 15 (by decide) ?_) (flag _ 16 (by decide) ?_)
  all_goals (first | exact Or.inl rfl | exact Or.inr rfl)

#print axioms NonosExtraction.IoapicRteIndex.rte_index_of_remappable_rte

end NonosExtraction.IoapicRteIndex
