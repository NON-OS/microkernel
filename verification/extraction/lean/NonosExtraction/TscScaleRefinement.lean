/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**TSC conversions never overflow silently and never divide by zero**,
on the extracted `scale` of `src/sys/timer/tsc/convert.rs`.
`scale_spec`: `scale x mul div` never panics; it answers 0 when `div` is
0, and otherwise `x * mul / div` computed in 128 bits, clamped to the
largest 64-bit value. `ticks_to_ns_spec` and its siblings: each
conversion never panics and is `scale` of its constant and the
frequency it loads.
-/

import SysTimerTscConvert.Funs

open Aeneas Aeneas.Std Result
open nonos_x_sys_timer_tsc_convert

set_option linter.hashCommand false

namespace NonosExtraction.TscScale

/-- What `scale` computes. -/
def scaled (x mul div : Nat) : Nat := if div = 0 then 0 else min (x * mul / div) U64.max

theorem scale_spec (x mul div : Std.U64) :
    sys.timer.tsc.convert.scale x mul div ⦃ r => r.val = scaled x.val mul.val div.val ⦄ := by
  unfold sys.timer.tsc.convert.scale
  split
  · rename_i h; simp [scaled, h]
  · rename_i h
    have hd : div.val ≠ 0 := fun e => h (UScalar.eq_of_val_eq (by simpa using e))
    simp only [lift, bind_tc_ok]
    have c128 : ∀ y : Std.U64, (UScalar.cast UScalarTy.U128 y).val = y.val := fun y =>
      UScalar.cast_val_mod_pow_greater_numBits_eq _ _ (by simp [UScalarTy.numBits])
    have hx : x.val < 2 ^ 64 := by scalar_tac
    have hm : mul.val < 2 ^ 64 := by scalar_tac
    have hb : x.val * mul.val < 2 ^ 128 := by
      have := Nat.mul_lt_mul'' hx hm; omega
    step as ⟨i2, i2_post⟩
    step as ⟨i4, i4_post⟩
    rw [c128, c128] at i2_post
    rw [c128] at i4_post
    simp only [U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from, core.num.tryFromUScalar,
      core.result.Result.unwrap_or, scaled, hd, if_false]
    have h64 : U64.max = 2 ^ 64 - 1 := by simp [U64.max, U64.numBits]
    have hu : UScalar.max UScalarTy.U64 = 2 ^ 64 - 1 := by simpa [UScalar.max, UScalarTy.numBits] using h64
    rw [i2_post] at i4_post
    split
    · rename_i hle
      simp only [bind_tc_ok, WP.spec_ok]
      rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by simp only [UScalarTy.numBits]; omega), i4_post,
        Nat.min_eq_left (by omega)]
    · rename_i hle
      simp only [bind_tc_ok, WP.spec_ok, core.num.U64.MAX]
      rw [Nat.min_eq_right (by omega)]
      simp [U64.rMax, h64]

attribute [local step] scale_spec

theorem ticks_to_ns_spec (t : Std.U64) :
    sys.timer.tsc.convert.ticks_to_ns t ⦃ r => ∃ f : Std.U64, r.val = scaled t.val 1000000000 f.val ⦄ := by
  unfold sys.timer.tsc.convert.ticks_to_ns sys.timer.tsc.consts.TSC_FREQ_HZ
  step*
  rfl

theorem ticks_to_us_spec (t : Std.U64) :
    sys.timer.tsc.convert.ticks_to_us t ⦃ r => ∃ f : Std.U64, r.val = scaled t.val 1000000 f.val ⦄ := by
  unfold sys.timer.tsc.convert.ticks_to_us sys.timer.tsc.consts.TSC_FREQ_HZ
  step*
  rfl

theorem ticks_to_ms_spec (t : Std.U64) :
    sys.timer.tsc.convert.ticks_to_ms t ⦃ r => ∃ f : Std.U64, r.val = scaled t.val 1000 f.val ⦄ := by
  unfold sys.timer.tsc.convert.ticks_to_ms sys.timer.tsc.consts.TSC_FREQ_HZ
  step*
  rfl

theorem us_to_ticks_spec (t : Std.U64) :
    sys.timer.tsc.convert.us_to_ticks t ⦃ r => ∃ f : Std.U64, r.val = scaled t.val f.val 1000000 ⦄ := by
  unfold sys.timer.tsc.convert.us_to_ticks sys.timer.tsc.consts.TSC_FREQ_HZ
  step*
  rfl

theorem ms_to_ticks_spec (t : Std.U64) :
    sys.timer.tsc.convert.ms_to_ticks t ⦃ r => ∃ f : Std.U64, r.val = scaled t.val f.val 1000 ⦄ := by
  unfold sys.timer.tsc.convert.ms_to_ticks sys.timer.tsc.consts.TSC_FREQ_HZ
  step*
  rfl

#print axioms scale_spec
#print axioms ticks_to_ns_spec
#print axioms ticks_to_us_spec
#print axioms ticks_to_ms_spec
#print axioms us_to_ticks_spec
#print axioms ms_to_ticks_spec

end NonosExtraction.TscScale
