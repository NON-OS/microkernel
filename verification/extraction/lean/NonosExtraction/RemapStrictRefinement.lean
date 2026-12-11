/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

VT-d interrupt remapping in strict mode, on the extracted code of
`src/arch/x86_64/iommu/regs/offsets/remap.rs`.

Compatibility-format interrupts (CFI) bypass the remapping table. The kernel
keeps CFI off: every global command it writes goes through `gcmd_strict`, and
it accepts the unit only when `is_strict` reads the status back.

- `gcmd_strict` keeps every persistent command bit except CFI (bit 23), and
  adds the one bit being set: CFI is never carried over from the persistent
  state.
- `is_strict` is true exactly when remapping is enabled (bit 25) and CFI is
  clear (bit 23).
-/

import NonosExtraction.OffsetsRemap
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_x_offsets_remap

set_option linter.hashCommand false

namespace NonosExtraction.RemapStrict

private theorem cfi : remap.GCMD_CFI = ok 8388608#u32 := by unfold remap.GCMD_CFI; rfl
private theorem ires : remap.GSTS_IRES = ok 33554432#u32 := by unfold remap.GSTS_IRES; rfl
private theorem cfis : remap.GSTS_CFIS = ok 8388608#u32 := by unfold remap.GSTS_CFIS; rfl

/-- **A command never carries CFI over.** -/
theorem gcmd_strict_drops_cfi (persistent bit : Std.U32) :
    ∃ r, remap.gcmd_strict persistent bit = ok r ∧ ∀ i,
      r.val.testBit i = ((persistent.val.testBit i && decide (i ≠ 23)) || bit.val.testBit i) := by
  refine ⟨persistent &&& ~~~8388608#u32 ||| bit, ?_, fun i => ?_⟩
  · unfold remap.gcmd_strict; simp only [cfi, lift, bind_tc_ok]
  · rw [UScalar.val_or, Nat.testBit_or, UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not]
    have e : (8388608#u32 : Std.U32).val = 2 ^ 23 := rfl
    rw [e, Nat.testBit_two_pow]
    by_cases hi : i < 32
    · by_cases h23 : i = 23
      · subst h23; simp
      · simp [hi, h23, Ne.symm h23, UScalarTy.numBits]
    · rw [Bits.testBit_val_high persistent i (by simp [UScalarTy.numBits]; omega)]
      simp

/-- **Strict exactly when remapping is on and CFI is off.** -/
theorem is_strict_is_the_rule (status : Std.U32) :
    remap.is_strict status =
      ok (decide (status.val.testBit 25 = true ∧ status.val.testBit 23 = false)) := by
  unfold remap.is_strict
  simp only [ires, cfis, lift, bind_tc_ok]
  congr 1
  have hm : ∀ i, (33554432#u32 ||| 8388608#u32 : Std.U32).val.testBit i = (i == 25 || i == 23) := by
    intro i
    rw [UScalar.val_or, Nat.testBit_or]
    rw [show (33554432#u32 : Std.U32).val = 2 ^ 25 from rfl,
      show (8388608#u32 : Std.U32).val = 2 ^ 23 from rfl, Nat.testBit_two_pow, Nat.testBit_two_pow]
    by_cases h1 : i = 25
    · subst h1; decide
    · by_cases h2 : i = 23
      · subst h2; decide
      · simp [h1, h2, Ne.symm h1, Ne.symm h2]
  apply decide_eq_decide.2
  constructor
  · intro h
    have t := fun i => congrArg (fun x : Std.U32 => x.val.testBit i) h
    have t25 := t 25; have t23 := t 23
    simp only [UScalar.val_and, Nat.testBit_and, hm] at t25 t23
    rw [show (33554432#u32 : Std.U32).val = 2 ^ 25 from rfl, Nat.testBit_two_pow] at t25 t23
    simp at t25 t23
    exact ⟨t25, t23⟩
  · rintro ⟨h25, h23⟩
    apply UScalar.eq_of_val_eq
    apply Nat.eq_of_testBit_eq
    intro i
    rw [UScalar.val_and, Nat.testBit_and, hm,
      show (33554432#u32 : Std.U32).val = 2 ^ 25 from rfl, Nat.testBit_two_pow]
    by_cases h1 : i = 25
    · subst h1; simp [h25]
    · by_cases h2 : i = 23
      · subst h2; simp [h23]
      · simp [h1, h2, Ne.symm h1]

#print axioms NonosExtraction.RemapStrict.gcmd_strict_drops_cfi
#print axioms NonosExtraction.RemapStrict.is_strict_is_the_rule

end NonosExtraction.RemapStrict
