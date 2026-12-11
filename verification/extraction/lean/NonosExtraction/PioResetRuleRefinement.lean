/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which port writes reset the machine, on the extracted code of
`src/hardware/broker/pio/access/reset_rule.rs`.

The i8042 keyboard controller at port 0x64 pulses the reset line of the CPU on the
commands 0xD1 (write output port) and 0xF0 to 0xFF (pulse output lines). A
capsule holding a port grant covering 0x64 must not be able to reboot the
machine through it. The theorem: for any write of 1 to 4 bytes, `resets_machine`
is true exactly when the write covers 0x64 and the byte it puts there is 0xD1
or at least 0xF0. It never fails.
-/

import NonosExtraction.AccessResetRule

open Aeneas Aeneas.Std Result
open nonos_x_access_reset_rule

set_option linter.hashCommand false

namespace NonosExtraction.PioResetRule

/-- The byte a write of `value` at `port` puts at 0x64, when it reaches it. -/
def byteAt64 (port value : Nat) : Nat := value / 2 ^ (8 * (100 - port)) % 256

/-- **A write resets the machine exactly when it sends 0x64 a reset command.** -/
theorem resets_machine_is_the_rule (port : Std.U16) (width : Std.U8) (value : Std.U32)
    (hw : width.val ≤ 4) :
    reset_rule.resets_machine port width value =
      ok (decide (port.val ≤ 100 ∧ 100 - port.val < width.val ∧
        (byteAt64 port.val value.val = 0xD1 ∨ 0xF0 ≤ byteAt64 port.val value.val))) := by
  have h64 : reset_rule.I8042_COMMAND.val = 100 := by unfold reset_rule.I8042_COMMAND; rfl
  have hc := U16.checked_sub_bv_spec reset_rule.I8042_COMMAND port
  unfold reset_rule.resets_machine
  simp only [lift, bind_tc_ok]
  cases hs : U16.checked_sub reset_rule.I8042_COMMAND port with
  | none =>
    rw [hs] at hc; rw [h64] at hc
    simp only
    congr 1; symm; apply decide_eq_false; omega
  | some at1 =>
    rw [hs] at hc; rw [h64] at hc
    obtain ⟨hle, hav, -⟩ := hc
    simp only
    have e1 := core.convert.num.FromU32U16.from_val_eq at1
    have e2 := core.convert.num.FromU32U8.from_val_eq width
    by_cases hge : core.convert.num.FromU32U16.from at1 ≥ core.convert.num.FromU32U8.from width
    · have : width.val ≤ at1.val := by
        have := (UScalar.le_equiv _ _).1 hge; rw [e1, e2] at this; exact this
      simp only [hge, if_true]
      congr 1; symm; apply decide_eq_false; omega
    · have hlt : at1.val < width.val := by
        have := mt (UScalar.le_equiv (core.convert.num.FromU32U8.from width)
          (core.convert.num.FromU32U16.from at1)).2 hge
        rw [e1, e2] at this; omega
      simp only [hge, if_false]
      have e32 : UScalar.max .U32 = 4294967295 := by
        rw [UScalar.max_UScalarTy_U32_eq, U32.max_eq]
      obtain ⟨m, hm, hmv⟩ := WP.spec_imp_exists
        (UScalar.mul_spec (x := 8#u32) (y := core.convert.num.FromU32U16.from at1)
          (by rw [e32, e1]; simp; omega))
      rw [e1] at hmv; simp only [show (8#u32 : Std.U32).val = 8 from rfl] at hmv
      obtain ⟨sh, hsh, hshv, -⟩ := WP.spec_imp_exists
        (UScalar.ShiftRight_spec value m (by rw [hmv]; simp [UScalarTy.numBits]; omega))
      simp only [hm, hsh, bind_tc_ok]
      have hcmd : (UScalar.cast .U8 sh).val = byteAt64 port.val value.val := by
        rw [UScalar.cast_val_eq, hshv, hmv, hav, Nat.shiftRight_eq_div_pow, byteAt64]; rfl
      by_cases hd : UScalar.cast .U8 sh = 209#u8
      · have : byteAt64 port.val value.val = 0xD1 := by rw [← hcmd, hd]; rfl
        simp only [hd, if_true]
        congr 1; symm; apply decide_eq_true; exact ⟨by omega, by omega, Or.inl this⟩
      · have hdv : byteAt64 port.val value.val ≠ 0xD1 := fun e =>
          hd (UScalar.eq_of_val_eq (by rw [hcmd, e]; rfl))
        simp only [hd, if_false]
        congr 1
        apply decide_eq_decide.2
        rw [ge_iff_le, UScalar.le_equiv, hcmd, show (240#u8 : Std.U8).val = 240 from rfl]
        constructor
        · intro h; exact ⟨by omega, by omega, Or.inr h⟩
        · rintro ⟨-, -, h | h⟩
          · exact absurd h hdv
          · exact h

#print axioms NonosExtraction.PioResetRule.resets_machine_is_the_rule

end NonosExtraction.PioResetRule
