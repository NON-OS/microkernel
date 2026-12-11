/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether two port ranges overlap, on the extracted code of
`src/hardware/broker/pio/overlap.rs`.

The broker keeps two capsules' port grants apart with `meets`. The theorem: for
ranges given as (first port, count), `meets` is true exactly when both are
nonempty and they share a port, counted in 32 bits so a range running to the
top of the port space does not wrap. It never fails.
-/

import NonosExtraction.ModHardwareBrokerPioOverlap.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pio_overlap

set_option linter.hashCommand false

namespace NonosExtraction.PioMeets

private theorem c32 (x : Std.U16) : (UScalar.cast .U32 x).val = x.val := by
  have : x.val < 2 ^ 16 := x.bv.isLt
  rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt
  simp only [UScalarTy.numBits]; omega

/-- **Two port ranges meet exactly when both are nonempty and share a port.** -/
theorem meets_is_overlap (a0 al b0 bl : Std.U16) :
    hardware.broker.pio.overlap.meets (a0, al) (b0, bl) =
      ok (decide (al.val ≠ 0 ∧ bl.val ≠ 0 ∧ a0.val < b0.val + bl.val ∧
        b0.val < a0.val + al.val)) := by
  have e32 : UScalar.max .U32 = 4294967295 := by rw [UScalar.max_UScalarTy_U32_eq, U32.max_eq]
  have ha : a0.val < 65536 := a0.bv.isLt
  have hal : al.val < 65536 := al.bv.isLt
  have hb : b0.val < 65536 := b0.bv.isLt
  have hbl : bl.val < 65536 := bl.bv.isLt
  obtain ⟨a1, ha1, ha1v⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := UScalar.cast .U32 a0) (y := UScalar.cast .U32 al)
      (by rw [e32, c32, c32]; omega))
  obtain ⟨b1, hb1, hb1v⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := UScalar.cast .U32 b0) (y := UScalar.cast .U32 bl)
      (by rw [e32, c32, c32]; omega))
  rw [c32, c32] at ha1v hb1v
  unfold hardware.broker.pio.overlap.meets
  show ((do
    let a1' ← UScalar.cast .U32 a0 + UScalar.cast .U32 al
    let b1' ← UScalar.cast .U32 b0 + UScalar.cast .U32 bl
    if (al != 0#u16) = true then
      if (bl != 0#u16) = true then
        if UScalar.cast .U32 a0 < b1' then ok (decide (UScalar.cast .U32 b0 < a1'))
        else ok false
      else ok false
    else ok false) : Result Bool) = _
  simp only [ha1, hb1, bind_tc_ok]
  have z : ∀ x : Std.U16, (x = 0#u16) ↔ x.val = 0 :=
    fun x => ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩
  by_cases h1 : al.val = 0
  · simp [(z al).2 h1]
  · by_cases h2 : bl.val = 0
    · simp [(z bl).2 h2, h1, z]
    · have n1 : al ≠ 0#u16 := fun e => h1 ((z al).1 e)
      have n2 : bl ≠ 0#u16 := fun e => h2 ((z bl).1 e)
      simp only [n1, n2, bne_iff_ne, ne_eq, not_false_eq_true, if_true]
      by_cases h3 : UScalar.cast .U32 a0 < b1
      · have h3v := (UScalar.lt_equiv _ _).1 h3
        rw [c32, hb1v] at h3v
        simp only [h3, if_true]
        congr 1
        apply decide_eq_decide.2
        rw [UScalar.lt_equiv, c32, ha1v]
        constructor
        · intro h; exact ⟨h1, h2, h3v, h⟩
        · intro h; exact h.2.2.2
      · have h3v : ¬ a0.val < b0.val + bl.val := fun e =>
          h3 ((UScalar.lt_equiv _ _).2 (by rw [c32, hb1v]; exact e))
        simp only [h3, if_false]
        congr 1; symm; apply decide_eq_false
        exact fun h => h3v h.2.2.1

#print axioms NonosExtraction.PioMeets.meets_is_overlap

end NonosExtraction.PioMeets
