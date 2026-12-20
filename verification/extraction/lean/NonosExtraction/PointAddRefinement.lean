/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The point addition of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/point/ops.rs.

`ge_add_spec`: for points in extended coordinates with limbs within 2^25
of zero and T Z = X Y, `ge_to_cached`, `ge_add` and `ge_p1p1_to_p3` never
fail, and the point they give again has T Z = X Y and limbs within 2^25,
and has X / Z and Y / Z the twisted Edwards sums of the two inputs, with
the denominators cleared. `D2_value`: the constant `D2` is 2d.

Every limb bound is tracked through the sums and differences (`Bd`), so
each product stays within the inputs `fe_mul` takes; the identities are
then ring identities over ZMod p from T Z = X Y of the two inputs.

What this does not say: anything about `ge_double`, whose second
difference can leave the limb bound the `fe_mul` proof takes.
-/
import NonosExtraction.ModCryptoAsymmetricEd25519PointOps.Funs
import NonosExtraction.PointDecodeRefinement

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointAdd

open nonos_m_crypto_asymmetric_ed25519_point_ops
open NonosExtraction.FieldTobytes (P feV)
open NonosExtraction.FieldMul (Tight Fit)
open NonosExtraction.PointDecode (Fe limb_eq feV_limbs toZ)

/-- Every limb within `A` of zero. -/
def Bd (A : Int) (f : Fe) : Prop := ∀ i < 10, -A ≤ (f.val[i]!).val ∧ (f.val[i]!).val ≤ A

theorem bd_mono {A B : Int} {f : Fe} (h : Bd A f) (hle : A ≤ B) : Bd B f := fun i hi => by
  have := h i hi; omega

set_option maxRecDepth 100000 in
theorem mul_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b =
      nonos_m_crypto_asymmetric_ed25519_field_arithmetic.crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b := by
  rfl

theorem add_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.add.fe_add a b =
      nonos_m_crypto_asymmetric_ed25519_field_add.crypto.asymmetric.ed25519.field.add.fe_add a b := by
  rfl

theorem sub_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b =
      nonos_m_crypto_asymmetric_ed25519_field_add.crypto.asymmetric.ed25519.field.add.fe_sub a b := by
  rfl

theorem mul_bd (a b : Fe) (ha : Bd (3 * 2 ^ 25) a) (hb : Bd (3 * 2 ^ 25) b) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r =>
      feV r % P = feV a * feV b % P ∧ Bd (2 ^ 25) r ⦄ := by
  rw [mul_same]; exact FieldMul.fe_mul_spec a b ha hb

theorem add_bd (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_add a b ⦃ r =>
      feV r = feV a + feV b ∧ Bd (A + B) r ⦄ := by
  rw [add_same]
  have hab : ∀ i < 10, I32.min ≤ FieldAdd.limb a i + FieldAdd.limb b i ∧
      FieldAdd.limb a i + FieldAdd.limb b i ≤ I32.max := fun i hi => by
    have := ha i hi; have := hb i hi; rw [limb_eq a i, limb_eq b i]
    simp only [I32.min, I32.max]; scalar_tac
  refine WP.spec_mono (FieldAdd.fe_add_spec a b hab) fun r hr => ⟨?_, fun i hi => ?_⟩
  · rw [feV_limbs r, feV_limbs a, feV_limbs b]
    simp only [hr 0 (by omega), hr 1 (by omega), hr 2 (by omega), hr 3 (by omega),
      hr 4 (by omega), hr 5 (by omega), hr 6 (by omega), hr 7 (by omega), hr 8 (by omega),
      hr 9 (by omega)]
    ring
  · have := ha i hi; have := hb i hi; have := hr i hi
    rw [limb_eq r i, limb_eq a i, limb_eq b i] at *; omega

theorem sub_bd (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b ⦃ r =>
      feV r = feV a - feV b ∧ Bd (A + B) r ⦄ := by
  rw [sub_same]
  have hab : ∀ i < 10, I32.min ≤ FieldAdd.limb a i - FieldAdd.limb b i ∧
      FieldAdd.limb a i - FieldAdd.limb b i ≤ I32.max := fun i hi => by
    have := ha i hi; have := hb i hi; rw [limb_eq a i, limb_eq b i]
    simp only [I32.min, I32.max]; scalar_tac
  refine WP.spec_mono (FieldAdd.fe_sub_spec a b hab) fun r hr => ⟨?_, fun i hi => ?_⟩
  · rw [feV_limbs r, feV_limbs a, feV_limbs b]
    simp only [hr 0 (by omega), hr 1 (by omega), hr 2 (by omega), hr 3 (by omega),
      hr 4 (by omega), hr 5 (by omega), hr 6 (by omega), hr 7 (by omega), hr 8 (by omega),
      hr 9 (by omega)]
    ring
  · have := ha i hi; have := hb i hi; have := hr i hi
    rw [limb_eq r i, limb_eq a i, limb_eq b i] at *; omega

theorem D2_bd : Bd (3 * 2 ^ 25) crypto.asymmetric.ed25519.point.types.D2 := by
  intro i hi; unfold crypto.asymmetric.ed25519.point.types.D2
  interval_cases i <;> simp [Array.make]

/-- The constant `D2` is 2d, for d = -121665/121666 mod p. -/
theorem D2_value : (feV crypto.asymmetric.ed25519.point.types.D2 * 121666 + 2 * 121665) % P = 0 := by
  unfold crypto.asymmetric.ed25519.point.types.D2
  simp [feV, Array.make]
  unfold P
  norm_num

theorem copy_spec (a : Fe) : crypto.asymmetric.ed25519.field.types.fe_copy a ⦃ r => r = a ⦄ := by
  simp [crypto.asymmetric.ed25519.field.types.fe_copy]

theorem cast_eq {a b : Int} (h : a = b) : (a : ZMod (2 ^ 255 - 19)) = b := by rw [h]

/-- Adding a point in extended coordinates (X1 : Y1 : Z1 : T1) to one cached
    from (X2 : Y2 : Z2 : T2), with T Z = X Y for both, gives a point that
    again has T Z = X Y and whose X / Z and Y / Z are the twisted Edwards sums
    (x1 y2 + y1 x2) / (1 + d x1 x2 y1 y2) and (y1 y2 + x1 x2) / (1 - d x1 x2 y1 y2),
    written with 2d = `D2` and cleared of denominators. -/
theorem ge_add_spec (p q : crypto.asymmetric.ed25519.point.types.GeP3)
    (hpx : Tight p.x) (hpy : Tight p.y) (hpz : Tight p.z) (hpt : Tight p.t)
    (hqx : Tight q.x) (hqy : Tight q.y) (hqz : Tight q.z) (hqt : Tight q.t)
    (hp : feV p.t * feV p.z % P = feV p.x * feV p.y % P)
    (hq : feV q.t * feV q.z % P = feV q.x * feV q.y % P) :
    (do
      let c ← crypto.asymmetric.ed25519.point.ops.ge_to_cached q
      let r ← crypto.asymmetric.ed25519.point.ops.ge_add p c
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) ⦃ s =>
      feV s.x * (2 * (feV p.z * feV q.z) ^ 2 +
          feV crypto.asymmetric.ed25519.point.types.D2 * (feV p.x * feV q.x * feV p.y * feV q.y)) % P =
        feV s.z * (2 * (feV p.x * feV q.y + feV p.y * feV q.x) * (feV p.z * feV q.z)) % P ∧
      feV s.y * (2 * (feV p.z * feV q.z) ^ 2 -
          feV crypto.asymmetric.ed25519.point.types.D2 * (feV p.x * feV q.x * feV p.y * feV q.y)) % P =
        feV s.z * (2 * (feV p.y * feV q.y + feV p.x * feV q.x) * (feV p.z * feV q.z)) % P ∧
      feV s.t * feV s.z % P = feV s.x * feV s.y % P ∧
      Tight s.x ∧ Tight s.y ∧ Tight s.z ∧ Tight s.t ⦄ := by
  have hD := D2_bd
  unfold crypto.asymmetric.ed25519.point.ops.ge_to_cached
    crypto.asymmetric.ed25519.point.ops.ge_add crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3
  step with add_bd q.y q.x _ _ hqy hqx (by norm_num) as ⟨a, ha, ba⟩
  step with sub_bd q.y q.x _ _ hqy hqx (by norm_num) as ⟨b, hb, bb⟩
  step with copy_spec q.z as ⟨cz, hcz⟩
  simp only [hcz]
  step with mul_bd q.t _ (bd_mono hqt (by norm_num)) hD as ⟨t2d, ht2d, bt2d⟩
  step with add_bd p.y p.x _ _ hpy hpx (by norm_num) as ⟨ypx, hypx, bypx⟩
  step with sub_bd p.y p.x _ _ hpy hpx (by norm_num) as ⟨ymx, hymx, bymx⟩
  step with mul_bd ypx a (bd_mono bypx (by norm_num)) (bd_mono ba (by norm_num)) as ⟨pp, hpp, bpp⟩
  step with mul_bd ymx b (bd_mono bymx (by norm_num)) (bd_mono bb (by norm_num)) as ⟨mm, hmm, bmm⟩
  step with mul_bd p.t t2d (bd_mono hpt (by norm_num)) (bd_mono bt2d (by norm_num)) as ⟨tt, htt, btt⟩
  step with mul_bd p.z q.z (bd_mono hpz (by norm_num)) (bd_mono hqz (by norm_num)) as ⟨zz, hzz, bzz⟩
  step with add_bd zz zz _ _ bzz bzz (by norm_num) as ⟨zz2, hzz2, bzz2⟩
  step with sub_bd pp mm _ _ bpp bmm (by norm_num) as ⟨e, he, be⟩
  step with add_bd pp mm _ _ bpp bmm (by norm_num) as ⟨h, hh, bh⟩
  step with add_bd zz2 tt _ _ bzz2 btt (by norm_num) as ⟨g, hg, bg⟩
  step with sub_bd zz2 tt _ _ bzz2 btt (by norm_num) as ⟨f, hf, bf⟩
  step with mul_bd e f (bd_mono be (by norm_num)) (bd_mono bf (by norm_num)) as ⟨x3, hx3, bx3⟩
  step with mul_bd h g (bd_mono bh (by norm_num)) (bd_mono bg (by norm_num)) as ⟨y3, hy3, by3⟩
  step with mul_bd g f (bd_mono bg (by norm_num)) (bd_mono bf (by norm_num)) as ⟨z3, hz3, bz3⟩
  step with mul_bd e h (bd_mono be (by norm_num)) (bd_mono bh (by norm_num)) as ⟨t3, ht3, bt3⟩
  refine ⟨?_, ?_, ?_, bx3, by3, bz3, bt3⟩
  all_goals
    rw [toZ] at *
    have ca := cast_eq ha; have cb := cast_eq hb; have cypx := cast_eq hypx
    have cymx := cast_eq hymx; have czz2 := cast_eq hzz2; have ce := cast_eq he
    have ch := cast_eq hh; have cg := cast_eq hg; have cf := cast_eq hf
    push_cast at *
  · simp only [hx3, hz3, ce, cg, cf, hpp, hmm, htt, czz2, cypx, ca, cymx, cb, hzz, ht2d]
    linear_combination (-(((feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) - (feV p.t : (ZMod (2 ^ 255 - 19))) * ((feV q.t : (ZMod (2 ^ 255 - 19))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))))) * (((feV p.y : (ZMod (2 ^ 255 - 19))) + (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) + (feV q.x : (ZMod (2 ^ 255 - 19)))) - ((feV p.y : (ZMod (2 ^ 255 - 19))) - (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) - (feV q.x : (ZMod (2 ^ 255 - 19))))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))) * (feV q.t : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))))) * hp + (-(((feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) - (feV p.t : (ZMod (2 ^ 255 - 19))) * ((feV q.t : (ZMod (2 ^ 255 - 19))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))))) * (((feV p.y : (ZMod (2 ^ 255 - 19))) + (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) + (feV q.x : (ZMod (2 ^ 255 - 19)))) - ((feV p.y : (ZMod (2 ^ 255 - 19))) - (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) - (feV q.x : (ZMod (2 ^ 255 - 19))))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))) * (feV p.x : (ZMod (2 ^ 255 - 19))) * (feV p.y : (ZMod (2 ^ 255 - 19))))) * hq
  · simp only [hy3, hz3, ch, cg, cf, hpp, hmm, htt, czz2, cypx, ca, cymx, cb, hzz, ht2d]
    linear_combination (((feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.t : (ZMod (2 ^ 255 - 19))) * ((feV q.t : (ZMod (2 ^ 255 - 19))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))))) * (((feV p.y : (ZMod (2 ^ 255 - 19))) + (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) + (feV q.x : (ZMod (2 ^ 255 - 19)))) + ((feV p.y : (ZMod (2 ^ 255 - 19))) - (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) - (feV q.x : (ZMod (2 ^ 255 - 19))))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))) * (feV q.t : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19)))) * hp + (((feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.z : (ZMod (2 ^ 255 - 19))) * (feV q.z : (ZMod (2 ^ 255 - 19))) + (feV p.t : (ZMod (2 ^ 255 - 19))) * ((feV q.t : (ZMod (2 ^ 255 - 19))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))))) * (((feV p.y : (ZMod (2 ^ 255 - 19))) + (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) + (feV q.x : (ZMod (2 ^ 255 - 19)))) + ((feV p.y : (ZMod (2 ^ 255 - 19))) - (feV p.x : (ZMod (2 ^ 255 - 19)))) * ((feV q.y : (ZMod (2 ^ 255 - 19))) - (feV q.x : (ZMod (2 ^ 255 - 19))))) * (feV crypto.asymmetric.ed25519.point.types.D2 : (ZMod (2 ^ 255 - 19))) * (feV p.x : (ZMod (2 ^ 255 - 19))) * (feV p.y : (ZMod (2 ^ 255 - 19)))) * hq
  · simp only [hx3, hy3, hz3, ht3]
    ring

#print axioms D2_value
#print axioms ge_add_spec

end NonosExtraction.PointAdd
