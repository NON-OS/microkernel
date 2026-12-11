/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

An AMD-Vi device-table entry the kernel writes passes no interrupt untranslated,
on the extracted code of `src/arch/x86_64/iommu/amd_vi/intr_rule.rs`.

`remapped` builds the interrupt quadword of a device-table entry from the
remapping the address of the table. `passes_any` is the audit that reads one back: it
is true when the entry aborts nothing, passes a fixed interrupt class (INIT,
ExtInt, NMI, LINT0, LINT1) through, or forwards interrupts unmapped. The
theorem: whatever table address it is given, an entry `remapped` builds passes
nothing, so every device interrupt goes through the remapping table.
-/

import NonosExtraction.AmdViIntrRule

open Aeneas Aeneas.Std Result
open nonos_x_amd_vi_intr_rule

set_option linter.hashCommand false

namespace NonosExtraction.AmdViRemap

private theorem abort_all : intr_rule.ABORT_ALL = ok 1#u64 := by
  unfold intr_rule.ABORT_ALL; rfl
private theorem len_512 : intr_rule.TABLE_LEN_512 = ok 18#u64 := by
  unfold intr_rule.TABLE_LEN_512; rfl
private theorem intctl : intr_rule.INTCTL_REMAP = ok 2305843009213693952#u64 := by
  unfold intr_rule.INTCTL_REMAP; rfl
private theorem passes : intr_rule.PASSES = ok 14339461213547659264#u64 := by
  unfold intr_rule.PASSES; rfl
private theorem three60 : (3#u64 <<< 60#i32 : Result Std.U64) = ok 3458764513820540928#u64 := rfl
private theorem one60 : (1#u64 <<< 60#i32 : Result Std.U64) = ok 1152921504606846976#u64 := rfl

/-- `x` masked by the table mask, then masked by `c`, is zero when the two
    masks share no bit. -/
private theorem masked_off (t : Nat) (c : Nat) (h : 4503599627370432 &&& c = 0) :
    (t &&& 4503599627370432) &&& c = 0 := by
  rw [Nat.and_assoc, h, Nat.and_zero]

/-- **An entry `remapped` builds passes no interrupt untranslated.** -/
theorem remapped_passes_nothing (table : Std.U64) :
    ∃ q, intr_rule.remapped table = ok q ∧ intr_rule.passes_any q = ok false := by
  let C : Std.U64 := (1#u64 ||| 18#u64)
  refine ⟨C ||| (table &&& intr_rule.TABLE_MASK) ||| 2305843009213693952#u64, ?_, ?_⟩
  · unfold intr_rule.remapped
    simp only [abort_all, len_512, intctl, lift, bind_tc_ok]
    rfl
  · have hm : intr_rule.TABLE_MASK.val = 4503599627370432 := by
      unfold intr_rule.TABLE_MASK; rfl
    have hq : ∀ c : Std.U64,
        ((C ||| (table &&& intr_rule.TABLE_MASK) ||| 2305843009213693952#u64) &&& c).val =
          (table.val &&& 4503599627370432) &&& c.val |||
            (2305843009213693971 &&& c.val) := by
      intro c
      simp only [UScalar.val_and, UScalar.val_or, hm, C,
        show (1#u64 : Std.U64).val = 1 from rfl, show (18#u64 : Std.U64).val = 18 from rfl,
        show (2305843009213693952#u64 : Std.U64).val = 2305843009213693952 from rfl]
      have e : ∀ x : Nat, 1 ||| 18 ||| x ||| 2305843009213693952 = x ||| 2305843009213693971 := by
        intro x
        rw [show (2305843009213693971 : Nat) = 1 ||| 18 ||| 2305843009213693952 from rfl]
        ac_rfl
      rw [e, Nat.and_or_distrib_right]
    have h1 : ((C ||| (table &&& intr_rule.TABLE_MASK) ||| 2305843009213693952#u64) &&& 1#u64)
        ≠ 0#u64 := by
      intro e
      have := congrArg UScalar.val e
      rw [hq, masked_off _ _ (by rfl)] at this
      simp at this
    have h2 : ((C ||| (table &&& intr_rule.TABLE_MASK) ||| 2305843009213693952#u64) &&&
        14339461213547659264#u64) = 0#u64 := by
      apply UScalar.eq_of_val_eq
      rw [hq, masked_off _ _ (by rfl)]
      rfl
    have h3 : ((C ||| (table &&& intr_rule.TABLE_MASK) ||| 2305843009213693952#u64) &&&
        3458764513820540928#u64) ≠ 1152921504606846976#u64 := by
      intro e
      have := congrArg UScalar.val e
      rw [hq, masked_off _ _ (by rfl)] at this
      simp at this
    unfold intr_rule.passes_any
    simp only [abort_all, passes, three60, one60, lift, bind_tc_ok, h1, h2, if_false]
    simp [h3]

#print axioms NonosExtraction.AmdViRemap.remapped_passes_nothing

end NonosExtraction.AmdViRemap
