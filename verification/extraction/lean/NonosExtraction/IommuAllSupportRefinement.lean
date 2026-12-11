/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The features every VT-d unit supports, on the extracted code of
`src/arch/x86_64/iommu/regs/cap/shared.rs`.

A machine may have several remapping units; the kernel programs all of them the
same way, so it may use only what every one supports. The theorem: `all_support`
is the and of every capability word, a bit set exactly when every unit sets it,
and all 64 bits for no units. `Iterator::fold` and the `u64 & &u64` it calls
are the definitions in `NonosExtraction.Std.External`. It never fails.
-/

import NonosExtraction.ModArchX8664IommuRegsCapShared.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_regs_cap_shared

set_option linter.hashCommand false

namespace NonosExtraction.IommuAllSupport

private abbrev inst :=
  arch.x86_64.iommu.regs.cap.shared.all_support.closure.Insts.CoreOpsFunctionFnMutPairU64SharedU64U64

private theorem fold_and (l : List Std.U64) : ∀ acc : Std.U64, ∃ r,
    NonosExtraction.Std.iterFold inst l acc () = ok r ∧
      ∀ i, r.val.testBit i = (acc.val.testBit i && l.all (fun w => w.val.testBit i)) := by
  induction l with
  | nil => intro acc; exact ⟨acc, rfl, fun i => by simp⟩
  | cons w t ih =>
    intro acc
    obtain ⟨r, hr, hb⟩ := ih (acc &&& w)
    refine ⟨r, ?_, fun i => ?_⟩
    · show (do let r ← inst.call_mut () (acc, w); NonosExtraction.Std.iterFold inst t r.1 r.2) = _
      exact hr
    · rw [hb, UScalar.val_and, Nat.testBit_and]
      simp [Bool.and_assoc]

/-- **A bit is supported exactly when every unit supports it.** -/
theorem all_support_is_the_and (words : Slice Std.U64) :
    ∃ r, arch.x86_64.iommu.regs.cap.shared.all_support words = ok r ∧
      ∀ i, r.val.testBit i = (decide (i < 64) && words.val.all (fun w => w.val.testBit i)) := by
  obtain ⟨r, hr, hb⟩ := fold_and words.val (~~~0#u64)
  refine ⟨r, ?_, fun i => ?_⟩
  · unfold arch.x86_64.iommu.regs.cap.shared.all_support
    simp only [core.slice.Slice.iter, lift, bind_tc_ok,
      core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold, List.drop_zero]
    exact hr
  · rw [hb, Bits.testBit_val_not]
    simp [UScalarTy.numBits]

#print axioms NonosExtraction.IommuAllSupport.all_support_is_the_and

end NonosExtraction.IommuAllSupport
