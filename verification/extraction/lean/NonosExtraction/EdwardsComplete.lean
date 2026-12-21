/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The Ed25519 addition law is complete (F-11): on the curve
-x^2 + y^2 = 1 + d x^2 y^2 over the field of 2^255 - 19, with d the `D`
constant of src/crypto/asymmetric/ed25519/point/types.rs, the
denominators 1 + d x1 x2 y1 y2 and 1 - d x1 x2 y1 y2 of the sum are never
zero, so the formulas the point code runs need no special cases.

`d_not_square`: d is not a square, by the Euler criterion with the power
computed by `powMod`. `add_complete`: the general argument, for a = -1
with a square root of -1 and any non-square d. If d x1 x2 y1 y2 = e with
e^2 = 1, then d (x1 y1)^2 (r x2 + y2)^2 = (r x1 + e y1)^2 for both roots
r of -1 (`key`), so d is a square unless r x2 + y2 = 0 for both, which
forces y2 = 0 and then e = 0. `add_complete_D` applies it to the decoder
constants.
-/
import NonosExtraction.PointDecodeCompleteRefinement
import Mathlib.NumberTheory.LegendreSymbol.Basic

namespace NonosExtraction.EdwardsComplete

open nonos_m_crypto_asymmetric_ed25519_point_pack
open crypto.asymmetric.ed25519.point.types (D)
open NonosExtraction.FieldTobytes (P feV)
open NonosExtraction.FieldPrime (powMod powMod_eq)
open NonosExtraction.PointDecodeComplete (F cz sqrtm1_sq)

theorem cast_pow (b e : ℕ) (he : e < 2 ^ 256) :
    (b : F) ^ e = ((powMod (2 ^ 255 - 19) 256 b e : ℕ) : F) := by
  rw [powMod_eq _ _ _ _ he, ZMod.natCast_mod]; push_cast; rfl

/-- d = -121665/121666 mod p as a natural number below p. -/
def dN : ℕ := 37095705934669439343138083508754565189542113879843219016388785533085940283555

theorem d_eq : (dN : F) * 121666 + 121665 = 0 := by
  have : ((dN * 121666 + 121665 : ℕ) : F) = ((0 : ℕ) : F) :=
    (ZMod.natCast_eq_natCast_iff' _ _ _).mpr (by decide +kernel)
  push_cast at this; exact this

theorem d_not_square : ¬ IsSquare (dN : F) := by
  have h0 : (dN : F) ≠ 0 := fun h => by
    have := d_eq; rw [h] at this
    have : ((121665 : ℕ) : F) = ((0 : ℕ) : F) := by push_cast; linear_combination this
    exact absurd ((ZMod.natCast_eq_natCast_iff' _ _ _).mp this) (by decide +kernel)
  rw [ZMod.euler_criterion _ h0, cast_pow _ _ (by decide +kernel)]
  intro h
  exact absurd ((ZMod.natCast_eq_natCast_iff' _ 1 _).mp (h.trans Nat.cast_one.symm))
    (by decide +kernel)

theorem key (d r e x1 y1 x2 y2 : F) (hr : r ^ 2 = -1) (he : e ^ 2 = 1)
    (h1 : -x1 ^ 2 + y1 ^ 2 = 1 + d * x1 ^ 2 * y1 ^ 2)
    (h2 : -x2 ^ 2 + y2 ^ 2 = 1 + d * x2 ^ 2 * y2 ^ 2)
    (hm : d * x1 * x2 * y1 * y2 = e) :
    d * (x1 * y1) ^ 2 * (r * x2 + y2) ^ 2 = (r * x1 + e * y1) ^ 2 := by
  linear_combination d * x1 ^ 2 * y1 ^ 2 * h2 - h1 + (d * x1 * x2 * y1 * y2 + e) * hm +
    2 * r * x1 * y1 * hm + (1 - y1 ^ 2) * he + (d * x1 ^ 2 * y1 ^ 2 * x2 ^ 2 - x1 ^ 2) * hr

theorem not_unit (d r e x1 y1 x2 y2 : F) (hd : ¬ IsSquare d) (hr : r ^ 2 = -1) (he : e ^ 2 = 1)
    (h1 : -x1 ^ 2 + y1 ^ 2 = 1 + d * x1 ^ 2 * y1 ^ 2)
    (h2 : -x2 ^ 2 + y2 ^ 2 = 1 + d * x2 ^ 2 * y2 ^ 2)
    (hm : d * x1 * x2 * y1 * y2 = e) : r * x2 + y2 = 0 := by
  by_contra hz
  have hu : x1 * y1 ≠ 0 := fun h => by
    have : e = 0 := by rw [← hm]; linear_combination x2 * y2 * d * h
    rw [this] at he; norm_num at he
  apply hd
  refine ⟨(r * x1 + e * y1) / (x1 * y1 * (r * x2 + y2)), ?_⟩
  have := key d r e x1 y1 x2 y2 hr he h1 h2 hm
  rw [← sq, div_pow]
  exact (eq_div_iff (pow_ne_zero 2 (mul_ne_zero hu hz))).mpr (by linear_combination this)

/-- Twisted Edwards addition with a = -1 has nonzero denominators on the
    curve when d is not a square. -/
theorem add_complete (d s x1 y1 x2 y2 : F) (hd : ¬ IsSquare d) (hs : s ^ 2 = -1)
    (h1 : -x1 ^ 2 + y1 ^ 2 = 1 + d * x1 ^ 2 * y1 ^ 2)
    (h2 : -x2 ^ 2 + y2 ^ 2 = 1 + d * x2 ^ 2 * y2 ^ 2) :
    1 + d * x1 * x2 * y1 * y2 ≠ 0 ∧ 1 - d * x1 * x2 * y1 * y2 ≠ 0 := by
  have hs' : (-s) ^ 2 = -1 := by rw [neg_sq]; exact hs
  have two : (2 : F) ≠ 0 := by
    have : ((2 : ℕ) : F) ≠ ((0 : ℕ) : F) := fun h =>
      absurd ((ZMod.natCast_eq_natCast_iff' _ _ _).mp h) (by decide +kernel)
    simpa using this
  have bad : ∀ e : F, e ^ 2 = 1 → d * x1 * x2 * y1 * y2 = e → False := fun e he hm => by
    have ha := not_unit d s e x1 y1 x2 y2 hd hs he h1 h2 hm
    have hb := not_unit d (-s) e x1 y1 x2 y2 hd hs' he h1 h2 hm
    have hy : y2 = 0 := by
      have : 2 * y2 = 0 := by linear_combination ha + hb
      exact (mul_eq_zero.mp this).resolve_left two
    rw [hy] at hm; simp at hm; rw [← hm] at he; norm_num at he
  exact ⟨fun h => bad (-1) (by norm_num) (by linear_combination h),
    fun h => bad 1 (by norm_num) (by linear_combination -h)⟩


theorem D_eq_dN : (feV D : F) = dN := by
  have h := cz (b := 0) (by rw [PointDecode.D_value]; rfl)
  push_cast at h
  have h6 : ((121666 : ℕ) : F) ≠ ((0 : ℕ) : F) := fun e =>
    absurd ((ZMod.natCast_eq_natCast_iff' _ _ _).mp e) (by decide +kernel)
  push_cast at h6
  have := d_eq
  exact mul_right_cancel₀ h6 (by linear_combination h - this)

/-- The sum the point code computes has nonzero denominators for any two
    points on the curve. -/
theorem add_complete_D (x1 y1 x2 y2 : F)
    (h1 : -x1 ^ 2 + y1 ^ 2 = 1 + (feV D : F) * x1 ^ 2 * y1 ^ 2)
    (h2 : -x2 ^ 2 + y2 ^ 2 = 1 + (feV D : F) * x2 ^ 2 * y2 ^ 2) :
    1 + (feV D : F) * x1 * x2 * y1 * y2 ≠ 0 ∧
      1 - (feV D : F) * x1 * x2 * y1 * y2 ≠ 0 :=
  add_complete _ _ _ _ _ _ (D_eq_dN ▸ d_not_square) sqrtm1_sq h1 h2

#print axioms d_not_square
#print axioms add_complete
#print axioms add_complete_D

end NonosExtraction.EdwardsComplete
