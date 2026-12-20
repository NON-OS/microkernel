/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The point doubling of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/point/ops.rs.

`ge_double_spec`: for (X : Y : Z) with limbs within 2^25 of zero,
`ge_double` and `ge_p1p1_to_p3` never fail and give a point with T Z = X Y
and limbs within 2^25, whose X / Z and Y / Z are 2xy / (y^2 - x^2) and
(y^2 + x^2) / (2 - y^2 + x^2) for x = X / Z and y = Y / Z, the doubling
formulas of the curve for a = -1, with the denominators cleared.

The limb bounds are tracked as in `PointAddRefinement.lean`; 2Z^2 is
one carried product, so each `fe_mul` input stays within 3 * 2^25.
-/
import NonosExtraction.PointAddRefinement

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointDouble

open nonos_m_crypto_asymmetric_ed25519_point_ops
open NonosExtraction.FieldTobytes (P feV)
open NonosExtraction.FieldMul (Tight)
open NonosExtraction.PointDecode (Fe toZ)
open NonosExtraction.PointAdd (Bd bd_mono mul_bd add_bd sub_bd cast_eq)

theorem sq_bd (a : Fe) (ha : Bd (3 * 2 ^ 25) a) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq a ⦃ r =>
      feV r % P = feV a * feV a % P ∧ Bd (2 ^ 25) r ⦄ := by
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_sq
  exact mul_bd a a ha ha

/-- Doubling a point (X : Y : Z) with limbs within 2^25 of zero through
    `ge_double` and `ge_p1p1_to_p3` never fails and gives a point with
    T Z = X Y and limbs within 2^25, whose X / Z and Y / Z are, for
    x = X / Z and y = Y / Z, 2xy / (y^2 - x^2) and (y^2 + x^2) / (2 - y^2 + x^2),
    with the denominators cleared. -/
theorem ge_double_spec (p : crypto.asymmetric.ed25519.point.types.GeP2)
    (hx : Tight p.x) (hy : Tight p.y) (hz : Tight p.z) :
    (do
      let r ← crypto.asymmetric.ed25519.point.ops.ge_double p
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) ⦃ s =>
      feV s.x * (feV p.y * feV p.y - feV p.x * feV p.x) % P =
        feV s.z * (2 * feV p.x * feV p.y) % P ∧
      feV s.y * (2 * feV p.z * feV p.z - feV p.y * feV p.y + feV p.x * feV p.x) % P =
        feV s.z * (feV p.y * feV p.y + feV p.x * feV p.x) % P ∧
      feV s.t * feV s.z % P = feV s.x * feV s.y % P ∧
      Tight s.x ∧ Tight s.y ∧ Tight s.z ∧ Tight s.t ⦄ := by
  unfold crypto.asymmetric.ed25519.point.ops.ge_double crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3
  step with sq_bd p.x (bd_mono hx (by norm_num)) as ⟨xx, hxx, bxx⟩
  step with sq_bd p.y (bd_mono hy (by norm_num)) as ⟨yy, hyy, byy⟩
  step with add_bd p.z p.z _ _ hz hz (by norm_num) as ⟨z2, hz2, bz2⟩
  step with mul_bd z2 p.z (bd_mono bz2 (by norm_num)) (bd_mono hz (by norm_num)) as ⟨zz2, hzz2, bzz2⟩
  step with add_bd p.x p.y _ _ hx hy (by norm_num) as ⟨xpy, hxpy, bxpy⟩
  step with sq_bd xpy (bd_mono bxpy (by norm_num)) as ⟨xpy2, hxpy2, bxpy2⟩
  step with add_bd yy xx _ _ byy bxx (by norm_num) as ⟨ypx, hypx, bypx⟩
  step with sub_bd yy xx _ _ byy bxx (by norm_num) as ⟨ymx, hymx, bymx⟩
  step with sub_bd xpy2 ypx _ _ bxpy2 bypx (by norm_num) as ⟨e, he, be⟩
  step with sub_bd zz2 ymx _ _ bzz2 bymx (by norm_num) as ⟨f, hf, bf⟩
  step with mul_bd e f (bd_mono be (by norm_num)) (bd_mono bf (by norm_num)) as ⟨x3, hx3, bx3⟩
  step with mul_bd ypx ymx (bd_mono bypx (by norm_num)) (bd_mono bymx (by norm_num)) as ⟨y3, hy3, by3⟩
  step with mul_bd ymx f (bd_mono bymx (by norm_num)) (bd_mono bf (by norm_num)) as ⟨z3, hz3, bz3⟩
  step with mul_bd e ypx (bd_mono be (by norm_num)) (bd_mono bypx (by norm_num)) as ⟨t3, ht3, bt3⟩
  refine ⟨?_, ?_, ?_, bx3, by3, bz3, bt3⟩
  all_goals
    rw [toZ] at *
    have cz2 := cast_eq hz2; have cxpy := cast_eq hxpy; have cypx := cast_eq hypx
    have cymx := cast_eq hymx; have ce := cast_eq he; have cf := cast_eq hf
    push_cast at *
  · simp only [hx3, hz3, ce, hxpy2, cxpy, cypx, hxx, hyy, cf, hzz2, cz2, cymx]
    ring
  · simp only [hy3, hz3, cypx, cymx, cf, hzz2, cz2, hxx, hyy]
    ring
  · simp only [hx3, hy3, hz3, ht3]
    ring

#print axioms ge_double_spec

end NonosExtraction.PointDouble
