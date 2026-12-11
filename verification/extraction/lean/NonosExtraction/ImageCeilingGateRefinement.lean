/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The image ceiling at spawn, on the extracted code of
`src/security/image_ceiling/rule.rs`.

The installed bits of a capsule pass the gate exactly when every one of them is
under the ceiling the image was built with; otherwise the gate refuses and
names exactly the bits over it. Neither function fails.
-/

import NonosExtraction.ModSecurityImageCeilingRule.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_security_image_ceiling_rule

set_option linter.hashCommand false

namespace NonosExtraction.ImageCeilingGate

/-- The bits over the ceiling are exactly the requested bits it lacks. -/
theorem over_is_requested_minus_ceiling (req ceil : Std.U64) (i : Nat) :
    ∃ r, security.image_ceiling.rule.over req ceil = ok r ∧
      r.val.testBit i = (req.val.testBit i && !ceil.val.testBit i) := by
  refine ⟨req &&& ~~~ceil, by simp [security.image_ceiling.rule.over, lift], ?_⟩
  rw [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not]
  by_cases hi : i < 64
  · simp [hi, UScalarTy.numBits]
  · rw [Bits.testBit_val_high req i (by simp [UScalarTy.numBits]; omega)]
    simp

/-- **The gate passes exactly what the ceiling admits.** -/
theorem gate_passes_iff_under (req ceil : Std.U64) :
    ∃ r, security.image_ceiling.rule.gate req ceil = ok r ∧
      (r = .Ok () ↔ ∀ i, req.val.testBit i = true → ceil.val.testBit i = true) ∧
      ∀ ex, r = .Err ex → ∀ i, ex.val.testBit i = (req.val.testBit i && !ceil.val.testBit i) := by
  have hov : ∀ i, (req &&& ~~~ceil).val.testBit i = (req.val.testBit i && !ceil.val.testBit i) :=
    fun i => by
      obtain ⟨r, hr, hb⟩ := over_is_requested_minus_ceiling req ceil i
      simp [security.image_ceiling.rule.over, lift] at hr
      rw [← hr] at hb; exact hb
  unfold security.image_ceiling.rule.gate
  simp only [security.image_ceiling.rule.over, lift, bind_tc_ok]
  by_cases h0 : req &&& ~~~ceil = 0#u64
  · refine ⟨.Ok (), by rw [h0]; rfl, ?_, fun ex h => by cases h⟩
    simp only [true_iff]
    intro i hi
    have := hov i
    rw [h0] at this
    simp [hi] at this
    exact this
  · refine ⟨.Err (req &&& ~~~ceil), ?_, ?_, fun ex h => by cases h; exact hov⟩
    · split
      · rename_i e; exact absurd e h0
      · rfl
    · simp only [reduceCtorEq, false_iff]
      intro hall
      apply h0
      apply UScalar.eq_of_val_eq
      apply Nat.eq_of_testBit_eq
      intro i
      rw [hov i]
      cases hr : req.val.testBit i
      · simp
      · simp [hall i hr]

#print axioms NonosExtraction.ImageCeilingGate.over_is_requested_minus_ceiling
#print axioms NonosExtraction.ImageCeilingGate.gate_passes_iff_under

end NonosExtraction.ImageCeilingGate
