/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The point the kernel Ed25519 decoder returns (F-11, NKA-2026-169) on the
extracted code of src/crypto/asymmetric/ed25519/point/pack.rs.

`ge_unpack_spec`: `ge_unpack` never fails, and any point it returns lies on
the curve -x^2 + y^2 = 1 + d x^2 y^2 mod p, carries y as the encoding
writes it (below p), has Z = 1 and T = XY, and has x of the parity the
sign bit gives, so x = 0 never comes back with the sign bit set. Every
limb of X, Y, Z and T is within 2^25 of zero, the bound the scalar ladders
take. `D_value`: the constant `D`
is d = -121665/121666 mod p.

The field calls are bridged to the crates that prove them, each by `rfl`
on the same extracted body. The sign and parity tail is proved once over
the candidate x (`tail_spec`) and used for both the first root and the
root times sqrt(-1).

That every canonical encoding of a curve point is accepted is
`ge_unpack_complete` in PointDecodeCompleteRefinement.lean.
-/
import NonosExtraction.PointUnpackRefinement
import NonosExtraction.FieldSerializeRefinement
import NonosExtraction.FieldPowerRefinement
import NonosExtraction.FieldEqualRefinement
import NonosExtraction.FieldAddRefinement
import NonosExtraction.ModCryptoUtilConstantTimeCompare.Refinement

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointDecode

open nonos_m_crypto_asymmetric_ed25519_point_pack
open NonosExtraction.FieldTobytes (leval P feV Limbs)
open NonosExtraction.FieldMul (Tight Fit)

abbrev Fe := crypto.asymmetric.ed25519.field.types.Fe

theorem tight_fit {f : Fe} (h : Tight f) : Fit f := fun i hi => by have := h i hi; omega

theorem fit_limbs {f : Fe} (h : Fit f) : Limbs f := fun i hi => by have := h i hi; omega

set_option maxRecDepth 100000 in
theorem mul_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b =
      nonos_m_crypto_asymmetric_ed25519_field_arithmetic.crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b := by
  rfl

set_option maxRecDepth 100000 in
theorem pow2523_same (a : Fe) :
    crypto.asymmetric.ed25519.field.power.fe_pow2523 a =
      nonos_m_crypto_asymmetric_ed25519_field_power.crypto.asymmetric.ed25519.field.power.fe_pow2523 a := by
  rfl

set_option maxRecDepth 100000 in
theorem frombytes_same (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.field.serialize.fe_frombytes s =
      nonos_m_crypto_asymmetric_ed25519_field_serialize.crypto.asymmetric.ed25519.field.serialize.fe_frombytes s := by
  rfl

theorem add_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.add.fe_add a b =
      nonos_m_crypto_asymmetric_ed25519_field_add.crypto.asymmetric.ed25519.field.add.fe_add a b := by
  rfl

theorem sub_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b =
      nonos_m_crypto_asymmetric_ed25519_field_add.crypto.asymmetric.ed25519.field.add.fe_sub a b := by
  rfl

set_option maxRecDepth 100000 in
theorem odd_same (a : Fe) :
    crypto.asymmetric.ed25519.field.compare.fe_is_odd a =
      nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_is_odd a := by
  rfl

set_option maxRecDepth 100000 in
theorem equal_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.compare.fe_equal a b =
      nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_equal a b := by
  rfl

@[step] theorem mul_spec (a b : Fe) (ha : Fit a) (hb : Fit b) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r =>
      feV r % P = feV a * feV b % P ∧ Tight r ∧ Fit r ∧ Limbs r ⦄ := by
  rw [mul_same]
  exact WP.spec_mono (FieldMul.fe_mul_spec a b ha hb) fun r ⟨h1, h2⟩ =>
    ⟨h1, h2, tight_fit h2, fit_limbs (tight_fit h2)⟩

@[step] theorem sq_spec (a : Fe) (ha : Fit a) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq a ⦃ r =>
      feV r % P = feV a * feV a % P ∧ Tight r ∧ Fit r ∧ Limbs r ⦄ := by
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_sq
  exact mul_spec a a ha ha

@[step] theorem pow2523_spec (a : Fe) (ha : Fit a) :
    crypto.asymmetric.ed25519.field.power.fe_pow2523 a ⦃ r =>
      feV r % P = feV a ^ (2 ^ 252 - 3) % P ∧ Fit r ⦄ := by
  rw [pow2523_same]
  exact WP.spec_mono (FieldPower.fe_pow2523_spec a ha) fun r ⟨h1, h2⟩ => ⟨h2, h1⟩

@[step] theorem frombytes_spec (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.field.serialize.fe_frombytes s ⦃ r =>
      feV r % P = leval s.val % 2 ^ 255 % P ∧ Tight r ∧ Fit r ∧ Limbs r ⦄ := by
  rw [frombytes_same]
  exact WP.spec_mono (FieldSerialize.fe_frombytes_spec s) fun r ⟨h1, h2⟩ =>
    ⟨h1, h2, tight_fit h2, fit_limbs (tight_fit h2)⟩

theorem limb_eq (a : Fe) (i : Nat) : FieldAdd.limb a i = (a.val[i]!).val := by
  simp [FieldAdd.limb, List.getD_eq_getElem?_getD]; rfl

theorem feV_limbs (a : Fe) : feV a = FieldAdd.limb a 0 + FieldAdd.limb a 1 * 2 ^ 26 +
    FieldAdd.limb a 2 * 2 ^ 51 + FieldAdd.limb a 3 * 2 ^ 77 + FieldAdd.limb a 4 * 2 ^ 102 +
    FieldAdd.limb a 5 * 2 ^ 128 + FieldAdd.limb a 6 * 2 ^ 153 + FieldAdd.limb a 7 * 2 ^ 179 +
    FieldAdd.limb a 8 * 2 ^ 204 + FieldAdd.limb a 9 * 2 ^ 230 := by
  simp only [limb_eq a 0, limb_eq a 1,
    limb_eq a 2, limb_eq a 3,
    limb_eq a 4, limb_eq a 5,
    limb_eq a 6, limb_eq a 7,
    limb_eq a 8, limb_eq a 9]
  simp [feV]

@[step] theorem add_spec (a b : Fe) (ha : Tight a) (hb : Tight b) :
    crypto.asymmetric.ed25519.field.add.fe_add a b ⦃ r =>
      feV r = feV a + feV b ∧ Fit r ∧ Limbs r ⦄ := by
  rw [add_same]
  have hab : ∀ i < 10, I32.min ≤ FieldAdd.limb a i + FieldAdd.limb b i ∧
      FieldAdd.limb a i + FieldAdd.limb b i ≤ I32.max := fun i hi => by
    have := ha i hi; have := hb i hi; rw [limb_eq a i, limb_eq b i]
    simp only [I32.min, I32.max]; scalar_tac
  refine WP.spec_mono (FieldAdd.fe_add_spec a b hab) fun r hr => ?_
  have hf : Fit r := fun i hi => by
    have := ha i hi; have := hb i hi; have := hr i hi
    rw [limb_eq r i, limb_eq a i, limb_eq b i] at *; omega
  refine ⟨?_, hf, fit_limbs hf⟩
  rw [feV_limbs r, feV_limbs a, feV_limbs b]
  simp only [hr 0 (by omega), hr 1 (by omega), hr 2 (by omega), hr 3 (by omega), hr 4 (by omega),
    hr 5 (by omega), hr 6 (by omega), hr 7 (by omega), hr 8 (by omega), hr 9 (by omega)]
  ring

@[step] theorem sub_spec (a b : Fe) (ha : Tight a) (hb : Tight b) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b ⦃ r =>
      feV r = feV a - feV b ∧ Fit r ∧ Limbs r ∧
        ∀ i < 10, (r.val[i]!).val = (a.val[i]!).val - (b.val[i]!).val ⦄ := by
  rw [sub_same]
  have hab : ∀ i < 10, I32.min ≤ FieldAdd.limb a i - FieldAdd.limb b i ∧
      FieldAdd.limb a i - FieldAdd.limb b i ≤ I32.max := fun i hi => by
    have := ha i hi; have := hb i hi; rw [limb_eq a i, limb_eq b i]
    simp only [I32.min, I32.max]; scalar_tac
  refine WP.spec_mono (FieldAdd.fe_sub_spec a b hab) fun r hr => ?_
  have hf : Fit r := fun i hi => by
    have := ha i hi; have := hb i hi; have := hr i hi
    rw [limb_eq r i, limb_eq a i, limb_eq b i] at *; omega
  refine ⟨?_, hf, fit_limbs hf, fun i hi => by have := hr i hi; rwa [limb_eq r i, limb_eq a i, limb_eq b i] at this⟩
  rw [feV_limbs r, feV_limbs a, feV_limbs b]
  simp only [hr 0 (by omega), hr 1 (by omega), hr 2 (by omega), hr 3 (by omega), hr 4 (by omega),
    hr 5 (by omega), hr 6 (by omega), hr 7 (by omega), hr 8 (by omega), hr 9 (by omega)]
  ring

@[step] theorem odd_spec (a : Fe) (ha : Limbs a) :
    crypto.asymmetric.ed25519.field.compare.fe_is_odd a ⦃ r => r = true ↔ feV a % P % 2 = 1 ⦄ := by
  rw [odd_same]; exact FieldEqual.fe_is_odd_spec a ha

@[step] theorem equal_spec (a b : Fe) (ha : Limbs a) (hb : Limbs b) :
    crypto.asymmetric.ed25519.field.compare.fe_equal a b ⦃ r => r = true ↔ feV a % P = feV b % P ⦄ := by
  rw [equal_same]
  obtain ⟨sa, hsa, -⟩ := WP.spec_imp_exists (FieldEqual.tobytes_spec a ha)
  obtain ⟨sb, hsb, -⟩ := WP.spec_imp_exists (FieldEqual.tobytes_spec b hb)
  obtain ⟨r, hr, -⟩ := WP.spec_imp_exists
    (ModCryptoUtilConstantTimeCompareRefinement.crypto_util_constant_time_compare_ct_eq_32_never_fails sa sb)
  have h : nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_equal a b = ok r := by
    unfold nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_equal
    rw [hsa, bind_tc_ok, hsb, bind_tc_ok, FieldEqual.ct_same]
    exact hr
  rw [h]; simp only [WP.spec_ok]
  exact FieldEqual.fe_equal_spec a b ha hb r h

theorem one_eq : crypto.asymmetric.ed25519.field.types.Fe.one =
    ok (Array.make 10#usize [1#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := by
  rfl

theorem zero_eq : crypto.asymmetric.ed25519.field.types.Fe.zero =
    ok (Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := by
  rfl

@[step] theorem one_spec : crypto.asymmetric.ed25519.field.types.Fe.one ⦃ r => feV r = 1 ∧ Tight r ⦄ := by
  rw [one_eq]; simp only [WP.spec_ok]
  refine ⟨by simp [feV, Array.make], fun i hi => ?_⟩
  interval_cases i <;> simp [Array.make]

@[step] theorem zero_spec : crypto.asymmetric.ed25519.field.types.Fe.zero ⦃ r =>
    feV r = 0 ∧ Tight r ∧ Limbs r ∧ ∀ i < 10, (r.val[i]!).val = 0 ⦄ := by
  rw [zero_eq]; simp only [WP.spec_ok]
  have ht : Tight (Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := by
    intro i hi; interval_cases i <;> simp [Array.make]
  exact ⟨by simp [feV, Array.make], ht, fit_limbs (tight_fit ht), fun i hi => by
    interval_cases i <;> simp [Array.make]⟩

theorem D_fit : Fit crypto.asymmetric.ed25519.point.types.D := by
  intro i hi; unfold crypto.asymmetric.ed25519.point.types.D
  interval_cases i <;> simp [Array.make]

/-- The constant `D` of the decoder is d = -121665/121666 mod p. -/
theorem D_value : (feV crypto.asymmetric.ed25519.point.types.D * 121666 + 121665) % P = 0 := by
  unfold crypto.asymmetric.ed25519.point.types.D
  simp [feV, Array.make]
  unfold P
  norm_num

theorem sqrtm1_fit : Fit (Array.make 10#usize [
    (-32595792)#i32, (-7943725)#i32, 9377950#i32, 3500415#i32,
    12389472#i32, (-272473)#i32, (-25146209)#i32, (-2005654)#i32,
    326686#i32, 11406482#i32]) := by
  intro i hi; interval_cases i <;> simp [Array.make]


theorem parity_neg (X Y : Int) (hY : Y = -X) (hz : X % P ≠ 0) : Y % P % 2 = 1 - X % P % 2 := by
  subst hY; unfold P at *; omega

theorem tail_spec (s : Array Std.U8 32#usize) (c y f : Fe) (hc : Tight c) (hy : Fit y) (hf : Tight f) :
    (do
      let i ← Array.index_usize s 31#usize
      let i1 ← i >>> 7#i32
      let sign ← lift (i1 &&& 1#u8)
      if sign = 1#u8 then do
          let f4 ← crypto.asymmetric.ed25519.field.types.Fe.zero
          let b2 ← crypto.asymmetric.ed25519.field.compare.fe_equal c f4
          if b2 then ok none
            else do
              let b3 ← crypto.asymmetric.ed25519.field.compare.fe_is_odd c
              let i2 ← lift (UScalar.cast_fromBool .U8 b3)
              let x1 ← if i2 != sign then crypto.asymmetric.ed25519.field.add.fe_sub f4 c else ok c
              let f5 ← crypto.asymmetric.ed25519.field.arithmetic.fe_mul x1 y
              ok (some ({ x := x1, y := y, z := f, t := f5 } : crypto.asymmetric.ed25519.point.types.GeP3))
        else do
          let b2 ← crypto.asymmetric.ed25519.field.compare.fe_is_odd c
          let i2 ← lift (UScalar.cast_fromBool .U8 b2)
          let x1 ←
            if i2 != sign then do
                let f4 ← crypto.asymmetric.ed25519.field.types.Fe.zero
                crypto.asymmetric.ed25519.field.add.fe_sub f4 c
              else ok c
          let f4 ← crypto.asymmetric.ed25519.field.arithmetic.fe_mul x1 y
          ok (some ({ x := x1, y := y, z := f, t := f4 } : crypto.asymmetric.ed25519.point.types.GeP3))) ⦃ r => ∀ p, r = some p →
      p.y = y ∧ p.z = f ∧ feV p.t % P = feV p.x * feV y % P ∧
        (feV p.x = feV c ∨ feV p.x = -feV c) ∧ feV p.x % P % 2 = ((s.val[31]!).val : Int) / 128 ∧ Tight p.x ∧
        Tight p.z ∧ Tight p.t ⦄ := by
  have hcf := tight_fit hc
  have hcl := fit_limbs hcf
  have h31 : (s.val[31]!).val < 256 := by scalar_tac
  step
  step
  step
  have hsv : sign.val = (s.val[31]!).val / 128 := by
    rw [sign_post1]; simp [i1_post1, i_post, Nat.shiftRight_eq_div_pow, Nat.and_one_is_mod]
    scalar_tac
  split
  · step
    step
    split
    · simp
    · step
      step
      split
      · step
        step
        intro p hp; simp only [Option.some.injEq] at hp; subst hp; dsimp only
        rename_i hs hb2 hne
        have hs' : sign.val = 1 := by rw [hs]; rfl
        have hne' : i2.val ≠ sign.val := fun h => by simp [UScalar.eq_of_val_eq h] at hne
        have hz : feV c % P ≠ 0 := fun h => hb2 (b2_post.mpr (by rw [f4_post1, h]; rfl))
        have hx1 : feV x1 = -feV c := by rw [x1_post1, f4_post1]; ring
        have hxt : Tight x1 := fun i hi => by
          have := hc i hi; rw [x1_post4 i hi, f4_post4 i hi]; omega
        refine ⟨rfl, rfl, f5_post1, Or.inr hx1, ?_, hxt, hf, f5_post2⟩
        have hp := parity_neg _ _ hx1 hz
        cases b3 <;> simp at b3_post i2_post <;> omega
      · step
        intro p hp; simp only [Option.some.injEq] at hp; subst hp; dsimp only
        rename_i hs hb2 hne
        have hs' : sign.val = 1 := by rw [hs]; rfl
        have heq : i2.val = sign.val := by simpa using hne
        refine ⟨rfl, rfl, x1_post1, Or.inl rfl, ?_, hc, hf, x1_post2⟩
        cases b3 <;> simp at b3_post i2_post <;> omega
  · step
    step
    split
    · step
      step
      step
      intro p hp; simp only [Option.some.injEq] at hp; subst hp; dsimp only
      rename_i hs hne z hz1 hz2 hz3 hz4
      have hs' : sign.val ≠ 1 := fun h => hs (UScalar.eq_of_val_eq (by rw [h]; rfl))
      have hne' : i2.val ≠ sign.val := fun h => by simp [UScalar.eq_of_val_eq h] at hne
      have hx1 : feV x1 = -feV c := by rw [x1_post1, hz1]; ring
      have hxt : Tight x1 := fun i hi => by
        have := hc i hi; rw [x1_post4 i hi, hz4 i hi]; omega
      refine ⟨rfl, rfl, f4_post1, Or.inr hx1, ?_, hxt, hf, f4_post2⟩
      cases b2 <;> simp at b2_post i2_post
      · omega
      · have hp := parity_neg _ _ hx1 (fun h => by rw [h] at b2_post; simp at b2_post); omega
    · step
      intro p hp; simp only [Option.some.injEq] at hp; subst hp; dsimp only
      rename_i hs hne
      have hs' : sign.val ≠ 1 := fun h => hs (UScalar.eq_of_val_eq (by rw [h]; rfl))
      have heq : i2.val = sign.val := by simpa using hne
      refine ⟨rfl, rfl, x1_post1, Or.inl rfl, ?_, hc, hf, x1_post2⟩
      cases b2 <;> simp at b2_post i2_post <;> omega


theorem toZ (a b : ℤ) : a % P = b % P ↔ (a : ZMod (2 ^ 255 - 19)) = b := by
  rw [ZMod.intCast_eq_intCast_iff']; unfold P; norm_num

theorem curve (Y y2 one U f1 V X f3 x2v d : Int) (h1 : y2 % P = Y * Y % P) (hone : one = 1)
    (hU : U = y2 - one) (h2 : f1 % P = d * y2 % P) (hV : V = f1 + one) (h3 : f3 % P = X * X % P)
    (h4 : x2v % P = f3 * V % P) (h5 : x2v % P = U % P) :
    (Y * Y - X * X) % P = (1 + d * (X * X) * (Y * Y)) % P := by
  subst hone hU hV
  simp only [toZ] at *
  push_cast at *
  linear_combination h4 - h5 + ((f1 : ZMod (2 ^ 255 - 19)) + 1) * h3 +
    (X : ZMod (2 ^ 255 - 19)) * X * h2 + ((X : ZMod (2 ^ 255 - 19)) * X * d - 1) * h1

theorem leval_le : ∀ l : List Std.U8, leval l = ((Formal.Crypto.Ed25519Verify.le (l.map (·.val)) : ℕ) : ℤ)
  | [] => by simp [leval, Formal.Crypto.Ed25519Verify.le]
  | x :: xs => by
    simp only [leval, List.map_cons, Formal.Crypto.Ed25519Verify.le, leval_le xs]; push_cast; ring

theorem y_canonical (s : Array Std.U8 32#usize)
    (h : Formal.Crypto.Ed25519Verify.le (PointCanon.nums s) % 2 ^ 255 < PointCanon.P) (y : Int)
    (hy : y % P = leval s.val % 2 ^ 255 % P) : y % P = leval s.val % 2 ^ 255 := by
  rw [hy, leval_le]
  simp only [PointCanon.nums, PointCanon.P] at h
  unfold P
  omega

theorem sq_of_sign (a c : Int) (h : a = c ∨ a = -c) : a * a = c * c := by
  rcases h with h | h <;> rw [h]; ring

/-- A point `ge_unpack` returns lies on the curve -x^2 + y^2 = 1 + d x^2 y^2,
    has y as written in the encoding, Z = 1 and T = XY, and the parity of x
    is the sign bit, so x = 0 never comes back with the sign bit set; every
    limb of X, Y, Z and T is within 2^25 of zero. -/
theorem ge_unpack_spec (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.pack.ge_unpack s ⦃ r => ∀ p, r = some p →
      feV p.y % P = leval s.val % 2 ^ 255 ∧
      (feV p.y * feV p.y - feV p.x * feV p.x) % P =
        (1 + feV crypto.asymmetric.ed25519.point.types.D * (feV p.x * feV p.x) * (feV p.y * feV p.y)) % P ∧
      feV p.z = 1 ∧ feV p.t % P = feV p.x * feV p.y % P ∧
      feV p.x % P % 2 = ((s.val[31]!).val : Int) / 128 ∧ Tight p.x ∧ Tight p.y ∧
      Tight p.z ∧ Tight p.t ⦄ := by
  have hD := D_fit
  have hS := sqrtm1_fit
  unfold crypto.asymmetric.ed25519.point.pack.ge_unpack
  rw [PointUnpack.below_p_same]
  step with PointCanon.below_p_spec s as ⟨b, hb⟩
  split
  · rename_i hbt
    have hy' := y_canonical s (hb.mp hbt)
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    step
    have fin : ∀ c : Fe, (feV y * feV y - feV c * feV c) % P =
        (1 + feV crypto.asymmetric.ed25519.point.types.D * (feV c * feV c) * (feV y * feV y)) % P →
        ∀ r : Option crypto.asymmetric.ed25519.point.types.GeP3, (∀ p, r = some p →
          p.y = y ∧ p.z = f ∧ feV p.t % P = feV p.x * feV y % P ∧
          (feV p.x = feV c ∨ feV p.x = -feV c) ∧ feV p.x % P % 2 = ((s.val[31]!).val : Int) / 128 ∧
          Tight p.x ∧ Tight p.z ∧ Tight p.t) → ∀ p, r = some p →
      feV p.y % P = leval s.val % 2 ^ 255 ∧
      (feV p.y * feV p.y - feV p.x * feV p.x) % P =
        (1 + feV crypto.asymmetric.ed25519.point.types.D * (feV p.x * feV p.x) * (feV p.y * feV p.y)) % P ∧
      feV p.z = 1 ∧ feV p.t % P = feV p.x * feV p.y % P ∧
      feV p.x % P % 2 = ((s.val[31]!).val : Int) / 128 ∧ Tight p.x ∧ Tight p.y ∧
      Tight p.z ∧ Tight p.t := by
      intro c hc r hr p hp
      obtain ⟨hpy, hpz, hpt, hpx, hpar, hfx, hfz, hft⟩ := hr p hp
      rw [hpy, hpz, sq_of_sign _ _ hpx]
      exact ⟨hy' _ y_post1, hc, f_post1, hpt, hpar, hfx, y_post2, hpz ▸ hfz, hft⟩
    split
    · rename_i hb1
      exact WP.spec_mono (tail_spec s x y f x_post2 y_post3 f_post2) (fin x (curve _ _ _ _ _ _ _ _ _ _
        y2_post1 f_post1 u_post1 f1_post1 v_post1 f3_post1 x2v_post1 (b1_post.mp hb1)))
    · step
      step
      step
      step
      split
      · rename_i hb2
        exact WP.spec_mono (tail_spec s x1 y f x1_post2 y_post3 f_post2) (fin x1 (curve _ _ _ _ _ _ _ _ _ _
          y2_post1 f_post1 u_post1 f1_post1 v_post1 f4_post1 x2v1_post1 (b2_post.mp hb2)))
      · simp
  · simp

#print axioms D_value
#print axioms ge_unpack_spec

end NonosExtraction.PointDecode
