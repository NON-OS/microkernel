/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The group law of the Ed25519 curve (F-11): the affine Edwards sum
(x1 y2 + y1 x2) / (1 + d x1 x2 y1 y2), (y1 y2 + x1 x2) / (1 - d x1 x2 y1 y2)
keeps points on -x^2 + y^2 = 1 + d x^2 y^2, is commutative and
associative, has (0, 1) as identity and (-x, y) as the inverse of (x, y),
for any non-square d over the field of 2^255 - 19.

The denominators are nonzero by `EdwardsComplete.add_complete`. Each
polynomial identity is checked by `linear_combination` against the curve
equations of the points involved; the multipliers are the quotients of
dividing the identity by those equations, which form a Groebner basis
because their leading terms share no variable.
-/
import NonosExtraction.EdwardsComplete

namespace NonosExtraction.EdwardsGroup

open nonos_m_crypto_asymmetric_ed25519_point_pack
open NonosExtraction.FieldTobytes (feV)
open NonosExtraction.PointDecodeComplete (F sqrtm1_sq)
open NonosExtraction.EdwardsComplete (add_complete)

variable (d : F)

/-- The affine Edwards sum with a = -1. -/
def add (P Q : F × F) : F × F :=
  ((P.1 * Q.2 + P.2 * Q.1) / (1 + d * P.1 * Q.1 * P.2 * Q.2),
    (P.2 * Q.2 + P.1 * Q.1) / (1 - d * P.1 * Q.1 * P.2 * Q.2))

/-- `P` lies on -x^2 + y^2 = 1 + d x^2 y^2. -/
def OnCurve (P : F × F) : Prop := -P.1 ^ 2 + P.2 ^ 2 = 1 + d * P.1 ^ 2 * P.2 ^ 2

section

variable {d} {s : F} (hd : ¬ IsSquare d) (hs : s ^ 2 = -1)
include hd hs

theorem den (x1 y1 x2 y2 : F) (h1 : OnCurve d (x1, y1)) (h2 : OnCurve d (x2, y2)) :
    1 + d * x1 * x2 * y1 * y2 ≠ 0 ∧ 1 - d * x1 * x2 * y1 * y2 ≠ 0 :=
  add_complete d s x1 y1 x2 y2 hd hs h1 h2

theorem add_on_curve (x1 y1 x2 y2 : F) (h1 : OnCurve d (x1, y1)) (h2 : OnCurve d (x2, y2)) :
    OnCurve d (add d (x1, y1) (x2, y2)) := by
  obtain ⟨hD, hE⟩ := den hd hs x1 y1 x2 y2 h1 h2
  simp only [OnCurve, add] at *
  have key : -(x1 * y2 + y1 * x2) ^ 2 * (1 - d * x1 * x2 * y1 * y2) ^ 2 +
      (y1 * y2 + x1 * x2) ^ 2 * (1 + d * x1 * x2 * y1 * y2) ^ 2 -
      (1 + d * x1 * x2 * y1 * y2) ^ 2 * (1 - d * x1 * x2 * y1 * y2) ^ 2 -
      d * (x1 * y2 + y1 * x2) ^ 2 * (y1 * y2 + x1 * x2) ^ 2 = 0 := by
    linear_combination
      (d^3*x1^2*x2^4*y1^2*y2^4 - d^2*x1^2*x2^4*y2^4 + d^2*x2^4*y1^2*y2^4 - d^2*x2^4*y2^4 -
      d*x1^2*x2^4*y2^2 + d*x1^2*x2^2*y2^4 + d*x2^4*y1^2*y2^2 - 2*d*x2^4*y2^4 - d*x2^2*y1^2*y2^4
      - 2*d*x2^2*y2^2 - 2*x2^4*y2^2 + x2^4 + 2*x2^2*y2^4 - 4*x2^2*y2^2 + y2^4) * h1 +
      (d*x1^4*x2^2*y2^2 + 2*d*x1^2*x2^2*y2^2 + d*x2^2*y1^4*y2^2 - 2*d*x2^2*y1^2*y2^2 +
      d*x2^2*y2^2 + 2*x1^2*x2^2*y2^2 - x1^2*x2^2 + x1^2*y2^2 - 2*x2^2*y1^2*y2^2 + x2^2*y1^2 +
      2*x2^2*y2^2 - x2^2 - y1^2*y2^2 + y2^2 + 1) * h2
  generalize 1 + d * x1 * x2 * y1 * y2 = D at *
  generalize 1 - d * x1 * x2 * y1 * y2 = E at *
  field_simp
  linear_combination key

theorem add_assoc (x1 y1 x2 y2 x3 y3 : F) (h1 : OnCurve d (x1, y1)) (h2 : OnCurve d (x2, y2))
    (h3 : OnCurve d (x3, y3)) :
    add d (add d (x1, y1) (x2, y2)) (x3, y3) = add d (x1, y1) (add d (x2, y2) (x3, y3)) := by
  obtain ⟨a1, b1⟩ := den hd hs x1 y1 x2 y2 h1 h2
  obtain ⟨a2, b2⟩ := den hd hs x2 y2 x3 y3 h2 h3
  obtain ⟨a3, b3⟩ := den hd hs _ _ x3 y3 (add_on_curve hd hs x1 y1 x2 y2 h1 h2) h3
  obtain ⟨a4, b4⟩ := den hd hs x1 y1 _ _ h1 (add_on_curve hd hs x2 y2 x3 y3 h2 h3)
  simp only [OnCurve, add] at *
  have kx : ((x1 * y2 + y1 * x2) * (1 - d * x1 * x2 * y1 * y2) * y3 +
        (y1 * y2 + x1 * x2) * (1 + d * x1 * x2 * y1 * y2) * x3) *
      ((1 + d * x2 * x3 * y2 * y3) * (1 - d * x2 * x3 * y2 * y3) +
        d * x1 * y1 * (x2 * y3 + y2 * x3) * (y2 * y3 + x2 * x3)) -
      (x1 * (y2 * y3 + x2 * x3) * (1 + d * x2 * x3 * y2 * y3) +
        y1 * (x2 * y3 + y2 * x3) * (1 - d * x2 * x3 * y2 * y3)) *
      ((1 + d * x1 * x2 * y1 * y2) * (1 - d * x1 * x2 * y1 * y2) +
        d * (x1 * y2 + y1 * x2) * (y1 * y2 + x1 * x2) * x3 * y3) = 0 := by
    linear_combination
      (-d^2*x1*x2^4*x3^2*y2^3*y3 - d^2*x1*x2^3*x3*y2^4*y3^2 + d^2*x2^4*x3*y1*y2^3*y3^2 +
      d^2*x2^3*x3^2*y1*y2^4*y3 - d*x1*x2^4*x3^2*y2*y3 - d*x1*x2^3*x3^3*y2^2 - d*x1*x2^3*x3*y2^2
      + d*x1*x2^2*y2^3*y3^3 - d*x1*x2^2*y2^3*y3 + d*x1*x2*x3*y2^4*y3^2 + d*x2^4*x3*y1*y2*y3^2 +
      d*x2^3*y1*y2^2*y3^3 - d*x2^3*y1*y2^2*y3 - d*x2^2*x3^3*y1*y2^3 - d*x2^2*x3*y1*y2^3 -
      d*x2*x3^2*y1*y2^4*y3) * h1 + (d^2*x1^2*x2^2*x3^3*y1*y2*y3^2 -
      d^2*x1^2*x2*x3^2*y1*y2^2*y3^3 - d^2*x1*x2^2*x3^2*y1^2*y2*y3^3 +
      d^2*x1*x2*x3^3*y1^2*y2^2*y3^2 + d*x1^3*x2^2*x3^2*y2*y3 + d*x1^3*x2*x3^3*y3^2 +
      d*x1^3*x2*x3*y2^2*y3^2 + d*x1^3*x3^2*y2*y3^3 - d*x1^2*x2^2*x3*y1*y2*y3^2 -
      d*x1^2*x2*x3^2*y1*y2^2*y3 + d*x1^2*x2*x3^2*y1*y3^3 + d*x1^2*x3^3*y1*y2*y3^2 -
      d*x1*x2^2*x3^2*y1^2*y2*y3 + d*x1*x2^2*x3^2*y2*y3 - d*x1*x2*x3^3*y1^2*y3^2 +
      d*x1*x2*x3^3*y3^2 - d*x1*x2*x3*y1^2*y2^2*y3^2 + d*x1*x2*x3*y2^2*y3^2 -
      d*x1*x3^2*y1^2*y2*y3^3 + d*x1*x3^2*y2*y3^3 + d*x2^2*x3*y1^3*y2*y3^2 - d*x2^2*x3*y1*y2*y3^2
      + d*x2*x3^2*y1^3*y2^2*y3 - d*x2*x3^2*y1^3*y3^3 - d*x2*x3^2*y1*y2^2*y3 + d*x2*x3^2*y1*y3^3
      - d*x3^3*y1^3*y2*y3^2 + d*x3^3*y1*y2*y3^2 + x1^3*x2*x3^3 - x1^3*x2*x3*y3^2 + x1^3*x2*x3 +
      x1^3*x3^2*y2*y3 - x1^3*y2*y3^3 + x1^3*y2*y3 + x1^2*x2*x3^2*y1*y3 - x1^2*x2*y1*y3^3 +
      x1^2*x2*y1*y3 + x1^2*x3^3*y1*y2 - x1^2*x3*y1*y2*y3^2 + x1^2*x3*y1*y2 - x1*x2*x3^3*y1^2 +
      x1*x2*x3^3 + x1*x2*x3*y1^2*y3^2 - x1*x2*x3*y1^2 - x1*x2*x3*y3^2 + x1*x2*x3 -
      x1*x3^2*y1^2*y2*y3 + x1*x3^2*y2*y3 + x1*y1^2*y2*y3^3 - x1*y1^2*y2*y3 - x1*y2*y3^3 +
      x1*y2*y3 - x2*x3^2*y1^3*y3 + x2*x3^2*y1*y3 + x2*y1^3*y3^3 - x2*y1^3*y3 - x2*y1*y3^3 +
      x2*y1*y3 - x3^3*y1^3*y2 + x3^3*y1*y2 + x3*y1^3*y2*y3^2 - x3*y1^3*y2 - x3*y1*y2*y3^2 +
      x3*y1*y2) * h2 + (-d*x1^2*x2^2*x3*y1*y2 + d*x1^2*x2*y1*y2^2*y3 + d*x1*x2^2*y1^2*y2*y3 -
      d*x1*x2*x3*y1^2*y2^2 - x1^3*x2^3*x3 - x1^3*x2^2*y2*y3 + x1^3*x2*x3*y2^2 - x1^3*x2*x3 +
      x1^3*y2^3*y3 - x1^3*y2*y3 - x1^2*x2^3*y1*y3 - x1^2*x2^2*x3*y1*y2 + x1^2*x2*y1*y2^2*y3 -
      x1^2*x2*y1*y3 + x1^2*x3*y1*y2^3 - x1^2*x3*y1*y2 + x1*x2^3*x3*y1^2 - x1*x2^3*x3 +
      x1*x2^2*y1^2*y2*y3 - x1*x2^2*y2*y3 - x1*x2*x3*y1^2*y2^2 + x1*x2*x3*y1^2 + x1*x2*x3*y2^2 -
      x1*x2*x3 - x1*y1^2*y2^3*y3 + x1*y1^2*y2*y3 + x1*y2^3*y3 - x1*y2*y3 + x2^3*y1^3*y3 -
      x2^3*y1*y3 + x2^2*x3*y1^3*y2 - x2^2*x3*y1*y2 - x2*y1^3*y2^2*y3 + x2*y1^3*y3 +
      x2*y1*y2^2*y3 - x2*y1*y3 - x3*y1^3*y2^3 + x3*y1^3*y2 + x3*y1*y2^3 - x3*y1*y2) * h3
  have ky : ((y1 * y2 + x1 * x2) * (1 + d * x1 * x2 * y1 * y2) * y3 +
        (x1 * y2 + y1 * x2) * (1 - d * x1 * x2 * y1 * y2) * x3) *
      ((1 + d * x2 * x3 * y2 * y3) * (1 - d * x2 * x3 * y2 * y3) -
        d * x1 * y1 * (x2 * y3 + y2 * x3) * (y2 * y3 + x2 * x3)) -
      (y1 * (y2 * y3 + x2 * x3) * (1 + d * x2 * x3 * y2 * y3) +
        x1 * (x2 * y3 + y2 * x3) * (1 - d * x2 * x3 * y2 * y3)) *
      ((1 + d * x1 * x2 * y1 * y2) * (1 - d * x1 * x2 * y1 * y2) -
        d * (x1 * y2 + y1 * x2) * (y1 * y2 + x1 * x2) * x3 * y3) = 0 := by
    linear_combination
      (d^2*x1*x2^4*x3*y2^3*y3^2 + d^2*x1*x2^3*x3^2*y2^4*y3 - d^2*x2^4*x3^2*y1*y2^3*y3 -
      d^2*x2^3*x3*y1*y2^4*y3^2 + d*x1*x2^4*x3*y2*y3^2 + d*x1*x2^3*y2^2*y3^3 - d*x1*x2^3*y2^2*y3
      - d*x1*x2^2*x3^3*y2^3 - d*x1*x2^2*x3*y2^3 - d*x1*x2*x3^2*y2^4*y3 - d*x2^4*x3^2*y1*y2*y3 -
      d*x2^3*x3^3*y1*y2^2 - d*x2^3*x3*y1*y2^2 + d*x2^2*y1*y2^3*y3^3 - d*x2^2*y1*y2^3*y3 +
      d*x2*x3*y1*y2^4*y3^2) * h1 + (d^2*x1^2*x2^2*x3^2*y1*y2*y3^3 -
      d^2*x1^2*x2*x3^3*y1*y2^2*y3^2 - d^2*x1*x2^2*x3^3*y1^2*y2*y3^2 +
      d^2*x1*x2*x3^2*y1^2*y2^2*y3^3 - d*x1^3*x2^2*x3*y2*y3^2 - d*x1^3*x2*x3^2*y2^2*y3 +
      d*x1^3*x2*x3^2*y3^3 + d*x1^3*x3^3*y2*y3^2 + d*x1^2*x2^2*x3^2*y1*y2*y3 +
      d*x1^2*x2*x3^3*y1*y3^2 + d*x1^2*x2*x3*y1*y2^2*y3^2 + d*x1^2*x3^2*y1*y2*y3^3 +
      d*x1*x2^2*x3*y1^2*y2*y3^2 - d*x1*x2^2*x3*y2*y3^2 + d*x1*x2*x3^2*y1^2*y2^2*y3 -
      d*x1*x2*x3^2*y1^2*y3^3 - d*x1*x2*x3^2*y2^2*y3 + d*x1*x2*x3^2*y3^3 - d*x1*x3^3*y1^2*y2*y3^2
      + d*x1*x3^3*y2*y3^2 - d*x2^2*x3^2*y1^3*y2*y3 + d*x2^2*x3^2*y1*y2*y3 - d*x2*x3^3*y1^3*y3^2
      + d*x2*x3^3*y1*y3^2 - d*x2*x3*y1^3*y2^2*y3^2 + d*x2*x3*y1*y2^2*y3^2 - d*x3^2*y1^3*y2*y3^3
      + d*x3^2*y1*y2*y3^3 + x1^3*x2*x3^2*y3 - x1^3*x2*y3^3 + x1^3*x2*y3 + x1^3*x3^3*y2 -
      x1^3*x3*y2*y3^2 + x1^3*x3*y2 + x1^2*x2*x3^3*y1 - x1^2*x2*x3*y1*y3^2 + x1^2*x2*x3*y1 +
      x1^2*x3^2*y1*y2*y3 - x1^2*y1*y2*y3^3 + x1^2*y1*y2*y3 - x1*x2*x3^2*y1^2*y3 + x1*x2*x3^2*y3
      + x1*x2*y1^2*y3^3 - x1*x2*y1^2*y3 - x1*x2*y3^3 + x1*x2*y3 - x1*x3^3*y1^2*y2 + x1*x3^3*y2
      + x1*x3*y1^2*y2*y3^2 - x1*x3*y1^2*y2 - x1*x3*y2*y3^2 + x1*x3*y2 - x2*x3^3*y1^3 +
      x2*x3^3*y1 + x2*x3*y1^3*y3^2 - x2*x3*y1^3 - x2*x3*y1*y3^2 + x2*x3*y1 - x3^2*y1^3*y2*y3 +
      x3^2*y1*y2*y3 + y1^3*y2*y3^3 - y1^3*y2*y3 - y1*y2*y3^3 + y1*y2*y3) * h2 +
      (-d*x1^2*x2^2*y1*y2*y3 + d*x1^2*x2*x3*y1*y2^2 + d*x1*x2^2*x3*y1^2*y2 -
      d*x1*x2*y1^2*y2^2*y3 - x1^3*x2^3*y3 - x1^3*x2^2*x3*y2 + x1^3*x2*y2^2*y3 - x1^3*x2*y3 +
      x1^3*x3*y2^3 - x1^3*x3*y2 - x1^2*x2^3*x3*y1 - x1^2*x2^2*y1*y2*y3 + x1^2*x2*x3*y1*y2^2 -
      x1^2*x2*x3*y1 + x1^2*y1*y2^3*y3 - x1^2*y1*y2*y3 + x1*x2^3*y1^2*y3 - x1*x2^3*y3 +
      x1*x2^2*x3*y1^2*y2 - x1*x2^2*x3*y2 - x1*x2*y1^2*y2^2*y3 + x1*x2*y1^2*y3 + x1*x2*y2^2*y3 -
      x1*x2*y3 - x1*x3*y1^2*y2^3 + x1*x3*y1^2*y2 + x1*x3*y2^3 - x1*x3*y2 + x2^3*x3*y1^3 -
      x2^3*x3*y1 + x2^2*y1^3*y2*y3 - x2^2*y1*y2*y3 - x2*x3*y1^3*y2^2 + x2*x3*y1^3 +
      x2*x3*y1*y2^2 - x2*x3*y1 - y1^3*y2^3*y3 + y1^3*y2*y3 + y1*y2^3*y3 - y1*y2*y3) * h3
  generalize 1 + d * x1 * x2 * y1 * y2 = D12 at *
  generalize 1 - d * x1 * x2 * y1 * y2 = E12 at *
  generalize 1 + d * x2 * x3 * y2 * y3 = D23 at *
  generalize 1 - d * x2 * x3 * y2 * y3 = E23 at *
  field_simp at a3 b3 a4 b4
  refine Prod.ext ?_ ?_
  · dsimp only
    field_simp
    rw [div_eq_div_iff (fun h => (div_ne_zero_iff.mp a3).1 (by linear_combination h))
      (fun h => (div_ne_zero_iff.mp a4).1 (by linear_combination h))]
    linear_combination kx
  · dsimp only
    field_simp
    rw [div_eq_div_iff (fun h => (div_ne_zero_iff.mp b3).1 (by linear_combination h))
      (fun h => (div_ne_zero_iff.mp b4).1 (by linear_combination h))]
    linear_combination ky

omit hd hs in
theorem add_comm (P Q : F × F) : add d P Q = add d Q P := by
  simp only [add]; refine Prod.ext ?_ ?_ <;> dsimp only <;> ring

omit hd hs in
theorem zero_add (P : F × F) : add d (0, 1) P = P := by
  simp [add]

theorem neg_add (x y : F) (h : OnCurve d (x, y)) : add d (-x, y) (x, y) = (0, 1) := by
  have hn : OnCurve d (-x, y) := by simp only [OnCurve] at *; linear_combination h
  obtain ⟨-, hE⟩ := den hd hs (-x) y x y hn h
  simp only [OnCurve, add] at *
  refine Prod.ext ?_ ?_ <;> dsimp only
  · ring
  · rw [div_eq_one_iff_eq hE]; linear_combination h

end

open crypto.asymmetric.ed25519.point.types (D) in
/-- The points of the Ed25519 curve, with d the decoder constant `D`. -/
abbrev Point := {P : F × F // OnCurve (feV D : F) P}

open crypto.asymmetric.ed25519.point.types (D) in
theorem D_not_square : ¬ IsSquare (feV D : F) :=
  EdwardsComplete.D_eq_dN ▸ EdwardsComplete.d_not_square

instance : Add Point :=
  ⟨fun P Q => ⟨add _ P.1 Q.1, add_on_curve D_not_square sqrtm1_sq _ _ _ _ P.2 Q.2⟩⟩

instance : Zero Point := ⟨⟨(0, 1), by simp [OnCurve]⟩⟩

instance : Neg Point :=
  ⟨fun P => ⟨(-P.1.1, P.1.2), by
    have := P.2; simp only [OnCurve] at *; linear_combination this⟩⟩

instance : AddCommGroup Point where
  add_assoc P Q R := Subtype.ext (add_assoc D_not_square sqrtm1_sq _ _ _ _ _ _ P.2 Q.2 R.2)
  zero_add P := Subtype.ext (zero_add P.1)
  add_zero P := Subtype.ext ((add_comm _ _).trans (zero_add P.1))
  neg_add_cancel P := Subtype.ext (neg_add D_not_square sqrtm1_sq _ _ P.2)
  add_comm P Q := Subtype.ext (add_comm P.1 Q.1)
  nsmul := nsmulRec
  zsmul := zsmulRec

#print axioms add_assoc
#print axioms instAddCommGroupPoint

end NonosExtraction.EdwardsGroup
