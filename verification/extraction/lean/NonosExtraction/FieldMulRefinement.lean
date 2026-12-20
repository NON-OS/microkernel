/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The field product of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/field/arithmetic.rs and field/carry.rs.

`fe_mul_spec`: for limbs within 3 * 2^25 of zero, `fe_mul` never fails, its
result is the product of the two values mod p = 2^255 - 19, and its limbs are
within 2^25 of zero. So it takes its own results again, and the sum or
difference of two of them. `fe_sq_spec` is the square.

The proof follows the split of the Rust: each of the ten limb sums of `dot`
is the integer sum of its products (`dot_spec`), the ref10 product schedule
is the product of the two values up to a multiple of p (`mul_poly`, by
ring), and the carry chain keeps the value mod p and brings every limb within
2^25 of zero (`carry_chain`, by omega; `fe_carry_spec`).
-/

import NonosExtraction.ModCryptoAsymmetricEd25519FieldArithmetic.Funs
import NonosExtraction.FieldTobytesRefinement
import Mathlib.Tactic.LinearCombination

open Aeneas Aeneas.Std Result
open nonos_m_crypto_asymmetric_ed25519_field_arithmetic

set_option linter.hashCommand false

namespace NonosExtraction.FieldMul
open NonosExtraction.FieldTobytes

@[step] theorem i64_to_i32 (x : I64) (h : -2 ^ 31 ≤ x.val ∧ x.val < 2 ^ 31) :
    lift (IScalar.cast .I32 x) ⦃ r => r.val = x.val ⦄ := by
  simp only [lift, WP.spec_ok]
  rw [IScalar.cast_val_eq]
  exact Int.bmod_eq_of_le (by simp; omega) (by simp; omega)

/-- The carry chain of `fe_carry` over the integers, one hypothesis per step
    in the shape its specification gives. -/
theorem carry_chain (c0 c1 c2 c3 c4 c5 c6 c7 c8 c9 i1 c11 c01 i3 c51 c41 i6 c21 c12 i8 c61 c52 i10 c31 c22 i12 c71 c62 i14 c42 c32 i16 c81 c72 i18 c53 c43 i20 c91 c82 i22 i23 c02 c92 i25 c13 c03 i carry i2 carry1 i4 i5 carry2 i7 carry3 i9 carry4 i11 carry5 i13 carry6 i15 carry7 i17 carry8 i19 carry9 i21 carry10 i24 carry11 i26 : Int)
    (w0 : -2 ^ 62 ≤ c0 ∧ c0 ≤ 2 ^ 62)
    (w1 : -2 ^ 62 ≤ c1 ∧ c1 ≤ 2 ^ 62)
    (w2 : -2 ^ 62 ≤ c2 ∧ c2 ≤ 2 ^ 62)
    (w3 : -2 ^ 62 ≤ c3 ∧ c3 ≤ 2 ^ 62)
    (w4 : -2 ^ 62 ≤ c4 ∧ c4 ≤ 2 ^ 62)
    (w5 : -2 ^ 62 ≤ c5 ∧ c5 ≤ 2 ^ 62)
    (w6 : -2 ^ 62 ≤ c6 ∧ c6 ≤ 2 ^ 62)
    (w7 : -2 ^ 62 ≤ c7 ∧ c7 ≤ 2 ^ 62)
    (w8 : -2 ^ 62 ≤ c8 ∧ c8 ≤ 2 ^ 62)
    (w9 : -2 ^ 62 ≤ c9 ∧ c9 ≤ 2 ^ 62)
    (i1_post : i1 = c0 + i)
    (c11_post : c11 = c1 + carry)
    (c01_post : c01 = c0 - i2)
    (i3_post : i3 = c4 + i)
    (c51_post : c51 = c5 + carry1)
    (c41_post : c41 = c4 - i4)
    (i6_post : i6 = c11 + i5)
    (c21_post : c21 = c2 + carry2)
    (c12_post : c12 = c11 - i7)
    (i8_post : i8 = c51 + i5)
    (c61_post : c61 = c6 + carry3)
    (c52_post : c52 = c51 - i9)
    (i10_post : i10 = c21 + i)
    (c31_post : c31 = c3 + carry4)
    (c22_post : c22 = c21 - i11)
    (i12_post : i12 = c61 + i)
    (c71_post : c71 = c7 + carry5)
    (c62_post : c62 = c61 - i13)
    (i14_post : i14 = c31 + i5)
    (c42_post : c42 = c41 + carry6)
    (c32_post : c32 = c31 - i15)
    (i16_post : i16 = c71 + i5)
    (c81_post : c81 = c8 + carry7)
    (c72_post : c72 = c71 - i17)
    (i18_post : i18 = c42 + i)
    (c53_post : c53 = c52 + carry8)
    (c43_post : c43 = c42 - i19)
    (i20_post : i20 = c81 + i)
    (c91_post : c91 = c9 + carry9)
    (c82_post : c82 = c81 - i21)
    (i22_post : i22 = c91 + i5)
    (i23_post : i23 = carry10 * 19)
    (c02_post : c02 = c01 + i23)
    (c92_post : c92 = c91 - i24)
    (i25_post : i25 = c02 + i)
    (c13_post : c13 = c12 + carry11)
    (c03_post : c03 = c02 - i26)
    (i_post : i = 2 ^ 25)
    (carry_post : carry = i1 / 2 ^ 26)
    (i2_post : i2 = carry * 2 ^ 26)
    (carry1_post : carry1 = i3 / 2 ^ 26)
    (i4_post : i4 = carry1 * 2 ^ 26)
    (i5_post : i5 = 2 ^ 24)
    (carry2_post : carry2 = i6 / 2 ^ 25)
    (i7_post : i7 = carry2 * 2 ^ 25)
    (carry3_post : carry3 = i8 / 2 ^ 25)
    (i9_post : i9 = carry3 * 2 ^ 25)
    (carry4_post : carry4 = i10 / 2 ^ 26)
    (i11_post : i11 = carry4 * 2 ^ 26)
    (carry5_post : carry5 = i12 / 2 ^ 26)
    (i13_post : i13 = carry5 * 2 ^ 26)
    (carry6_post : carry6 = i14 / 2 ^ 25)
    (i15_post : i15 = carry6 * 2 ^ 25)
    (carry7_post : carry7 = i16 / 2 ^ 25)
    (i17_post : i17 = carry7 * 2 ^ 25)
    (carry8_post : carry8 = i18 / 2 ^ 26)
    (i19_post : i19 = carry8 * 2 ^ 26)
    (carry9_post : carry9 = i20 / 2 ^ 26)
    (i21_post : i21 = carry9 * 2 ^ 26)
    (carry10_post : carry10 = i22 / 2 ^ 25)
    (i24_post : i24 = carry10 * 2 ^ 25)
    (carry11_post : carry11 = i25 / 2 ^ 26)
    (i26_post : i26 = carry11 * 2 ^ 26)
    : c03 * 2 ^ 0 + c13 * 2 ^ 26 + c22 * 2 ^ 51 + c32 * 2 ^ 77 + c43 * 2 ^ 102 + c53 * 2 ^ 128 + c62 * 2 ^ 153 + c72 * 2 ^ 179 + c82 * 2 ^ 204 + c92 * 2 ^ 230 = c0 * 2 ^ 0 + c1 * 2 ^ 26 + c2 * 2 ^ 51 + c3 * 2 ^ 77 + c4 * 2 ^ 102 + c5 * 2 ^ 128 + c6 * 2 ^ 153 + c7 * 2 ^ 179 + c8 * 2 ^ 204 + c9 * 2 ^ 230 - carry10 * (2 ^ 255 - 19) ∧
      (-2 ^ 25 ≤ c03 ∧ c03 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c13 ∧ c13 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c22 ∧ c22 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c32 ∧ c32 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c43 ∧ c43 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c53 ∧ c53 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c62 ∧ c62 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c72 ∧ c72 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c82 ∧ c82 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ c92 ∧ c92 ≤ 2 ^ 25) := by
  subst i1 c11 c01 i3 c51 c41 i6 c21 c12 i8 c61 c52 i10 c31 c22 i12 c71 c62 i14 c42 c32 i16 c81 c72 i18 c53 c43 i20 c91 c82 i22 i23 c02 c92 i25 c13 c03 i carry i2 carry1 i4 i5 carry2 i7 carry3 i9 carry4 i11 carry5 i13 carry6 i15 carry7 i17 carry8 i19 carry9 i21 carry10 i24 carry11 i26
  omega

/-- The ten carry inputs weighed at their limb positions. -/
def cV (c : Array I64 10#usize) : Int :=
  (c.val[0]!).val * 2 ^ 0 + (c.val[1]!).val * 2 ^ 26 + (c.val[2]!).val * 2 ^ 51 + (c.val[3]!).val * 2 ^ 77 + (c.val[4]!).val * 2 ^ 102 + (c.val[5]!).val * 2 ^ 128 + (c.val[6]!).val * 2 ^ 153 + (c.val[7]!).val * 2 ^ 179 + (c.val[8]!).val * 2 ^ 204 + (c.val[9]!).val * 2 ^ 230

/-- Each limb within 2^25 of zero, the bound `fe_carry` leaves. -/
def Tight (f : Fe) : Prop := ∀ i < 10, -2 ^ 25 ≤ (f.val[i]!).val ∧ (f.val[i]!).val ≤ 2 ^ 25

/-- Each limb within 3 * 2^25 of zero: the inputs `fe_mul` takes without an
    overflow, which covers its own outputs and their sums and differences. -/
def Fit (f : Fe) : Prop := ∀ i < 10, -(3 * 2 ^ 25) ≤ (f.val[i]!).val ∧ (f.val[i]!).val ≤ 3 * 2 ^ 25

set_option maxHeartbeats 4000000 in
theorem fe_carry_spec (c : Array I64 10#usize)
    (hc : ∀ i < 10, -2 ^ 62 ≤ (c.val[i]!).val ∧ (c.val[i]!).val ≤ 2 ^ 62) :
    crypto.asymmetric.ed25519.field.carry.fe_carry c ⦃ r => feV r % P = cV c % P ∧ Tight r ⦄ := by
  have b0 : -2 ^ 62 ≤ (c.val[0]'(by simp)).val ∧ (c.val[0]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 0 (by omega); simpa [getElem!_pos, show 0 < c.val.length by simp] using this
  have b1 : -2 ^ 62 ≤ (c.val[1]'(by simp)).val ∧ (c.val[1]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 1 (by omega); simpa [getElem!_pos, show 1 < c.val.length by simp] using this
  have b2 : -2 ^ 62 ≤ (c.val[2]'(by simp)).val ∧ (c.val[2]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 2 (by omega); simpa [getElem!_pos, show 2 < c.val.length by simp] using this
  have b3 : -2 ^ 62 ≤ (c.val[3]'(by simp)).val ∧ (c.val[3]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 3 (by omega); simpa [getElem!_pos, show 3 < c.val.length by simp] using this
  have b4 : -2 ^ 62 ≤ (c.val[4]'(by simp)).val ∧ (c.val[4]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 4 (by omega); simpa [getElem!_pos, show 4 < c.val.length by simp] using this
  have b5 : -2 ^ 62 ≤ (c.val[5]'(by simp)).val ∧ (c.val[5]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 5 (by omega); simpa [getElem!_pos, show 5 < c.val.length by simp] using this
  have b6 : -2 ^ 62 ≤ (c.val[6]'(by simp)).val ∧ (c.val[6]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 6 (by omega); simpa [getElem!_pos, show 6 < c.val.length by simp] using this
  have b7 : -2 ^ 62 ≤ (c.val[7]'(by simp)).val ∧ (c.val[7]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 7 (by omega); simpa [getElem!_pos, show 7 < c.val.length by simp] using this
  have b8 : -2 ^ 62 ≤ (c.val[8]'(by simp)).val ∧ (c.val[8]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 8 (by omega); simpa [getElem!_pos, show 8 < c.val.length by simp] using this
  have b9 : -2 ^ 62 ≤ (c.val[9]'(by simp)).val ∧ (c.val[9]'(by simp)).val ≤ 2 ^ 62 := by
    have := hc 9 (by omega); simpa [getElem!_pos, show 9 < c.val.length by simp] using this
  unfold crypto.asymmetric.ed25519.field.carry.fe_carry
  have t24 : I32.toNat 24#i32 = 24 := rfl
  have t25 : I32.toNat 25#i32 = 25 := rfl
  have t26 : I32.toNat 26#i32 = 26 := rfl
  step*
  all_goals
    simp only [t24, t25, t26, one_mul] at *
    have w0 : -2 ^ 62 ≤ c0.val ∧ c0.val ≤ 2 ^ 62 := by rw [c0_post]; exact b0
    have v0 : (c.val[0]!).val = c0.val := by rw [c0_post]; simp [getElem!_pos]
    have w1 : -2 ^ 62 ≤ c1.val ∧ c1.val ≤ 2 ^ 62 := by rw [c1_post]; exact b1
    have v1 : (c.val[1]!).val = c1.val := by rw [c1_post]; simp [getElem!_pos]
    have w2 : -2 ^ 62 ≤ c2.val ∧ c2.val ≤ 2 ^ 62 := by rw [c2_post]; exact b2
    have v2 : (c.val[2]!).val = c2.val := by rw [c2_post]; simp [getElem!_pos]
    have w3 : -2 ^ 62 ≤ c3.val ∧ c3.val ≤ 2 ^ 62 := by rw [c3_post]; exact b3
    have v3 : (c.val[3]!).val = c3.val := by rw [c3_post]; simp [getElem!_pos]
    have w4 : -2 ^ 62 ≤ c4.val ∧ c4.val ≤ 2 ^ 62 := by rw [c4_post]; exact b4
    have v4 : (c.val[4]!).val = c4.val := by rw [c4_post]; simp [getElem!_pos]
    have w5 : -2 ^ 62 ≤ c5.val ∧ c5.val ≤ 2 ^ 62 := by rw [c5_post]; exact b5
    have v5 : (c.val[5]!).val = c5.val := by rw [c5_post]; simp [getElem!_pos]
    have w6 : -2 ^ 62 ≤ c6.val ∧ c6.val ≤ 2 ^ 62 := by rw [c6_post]; exact b6
    have v6 : (c.val[6]!).val = c6.val := by rw [c6_post]; simp [getElem!_pos]
    have w7 : -2 ^ 62 ≤ c7.val ∧ c7.val ≤ 2 ^ 62 := by rw [c7_post]; exact b7
    have v7 : (c.val[7]!).val = c7.val := by rw [c7_post]; simp [getElem!_pos]
    have w8 : -2 ^ 62 ≤ c8.val ∧ c8.val ≤ 2 ^ 62 := by rw [c8_post]; exact b8
    have v8 : (c.val[8]!).val = c8.val := by rw [c8_post]; simp [getElem!_pos]
    have w9 : -2 ^ 62 ≤ c9.val ∧ c9.val ≤ 2 ^ 62 := by rw [c9_post]; exact b9
    have v9 : (c.val[9]!).val = c9.val := by rw [c9_post]; simp [getElem!_pos]
    obtain ⟨hC, hr⟩ := carry_chain c0.val c1.val c2.val c3.val c4.val c5.val c6.val c7.val c8.val c9.val i1.val c11.val c01.val i3.val c51.val c41.val i6.val c21.val c12.val i8.val c61.val c52.val i10.val c31.val c22.val i12.val c71.val c62.val i14.val c42.val c32.val i16.val c81.val c72.val i18.val c53.val c43.val i20.val c91.val c82.val i22.val i23.val c02.val c92.val i25.val c13.val c03.val i.val carry.val i2.val carry1.val i4.val i5.val carry2.val i7.val carry3.val i9.val carry4.val i11.val carry5.val i13.val carry6.val i15.val carry7.val i17.val carry8.val i19.val carry9.val i21.val carry10.val i24.val carry11.val i26.val w0 w1 w2 w3 w4 w5 w6 w7 w8 w9 (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption)
    first
    | omega
    | (refine ⟨?_, ?_⟩
       · simp only [feV, cV, Array.make, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9]
         simp [getElem!_pos, i27_post, i28_post, i29_post, i30_post, i31_post, i32_post, i33_post, i34_post, i35_post, i36_post]
         unfold P
         clear * - hC
         omega
       · intro j hj
         have hj' : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 := by omega
         rcases hj' with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [getElem!_pos, Array.make, i27_post, i28_post, i29_post, i30_post, i31_post, i32_post, i33_post, i34_post, i35_post, i36_post] <;> omega)
theorem dot_spec (x y : Array I64 10#usize)
    (hp : ∀ i < 10, -(3 * 2 ^ 57) ≤ (x.val[i]!).val * (y.val[i]!).val ∧ (x.val[i]!).val * (y.val[i]!).val ≤ 3 * 2 ^ 57) :
    crypto.asymmetric.ed25519.field.arithmetic.dot x y ⦃ r =>
      r.val = (x.val[0]!).val * (y.val[0]!).val + (x.val[1]!).val * (y.val[1]!).val + (x.val[2]!).val * (y.val[2]!).val + (x.val[3]!).val * (y.val[3]!).val + (x.val[4]!).val * (y.val[4]!).val + (x.val[5]!).val * (y.val[5]!).val + (x.val[6]!).val * (y.val[6]!).val + (x.val[7]!).val * (y.val[7]!).val + (x.val[8]!).val * (y.val[8]!).val + (x.val[9]!).val * (y.val[9]!).val ⦄ := by
  have p0 : -(3 * 2 ^ 57) ≤ (x.val[0]'(by simp)).val * (y.val[0]'(by simp)).val ∧ (x.val[0]'(by simp)).val * (y.val[0]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 0 (by omega); simpa [getElem!_pos, show 0 < x.val.length by simp, show 0 < y.val.length by simp] using this
  have p1 : -(3 * 2 ^ 57) ≤ (x.val[1]'(by simp)).val * (y.val[1]'(by simp)).val ∧ (x.val[1]'(by simp)).val * (y.val[1]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 1 (by omega); simpa [getElem!_pos, show 1 < x.val.length by simp, show 1 < y.val.length by simp] using this
  have p2 : -(3 * 2 ^ 57) ≤ (x.val[2]'(by simp)).val * (y.val[2]'(by simp)).val ∧ (x.val[2]'(by simp)).val * (y.val[2]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 2 (by omega); simpa [getElem!_pos, show 2 < x.val.length by simp, show 2 < y.val.length by simp] using this
  have p3 : -(3 * 2 ^ 57) ≤ (x.val[3]'(by simp)).val * (y.val[3]'(by simp)).val ∧ (x.val[3]'(by simp)).val * (y.val[3]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 3 (by omega); simpa [getElem!_pos, show 3 < x.val.length by simp, show 3 < y.val.length by simp] using this
  have p4 : -(3 * 2 ^ 57) ≤ (x.val[4]'(by simp)).val * (y.val[4]'(by simp)).val ∧ (x.val[4]'(by simp)).val * (y.val[4]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 4 (by omega); simpa [getElem!_pos, show 4 < x.val.length by simp, show 4 < y.val.length by simp] using this
  have p5 : -(3 * 2 ^ 57) ≤ (x.val[5]'(by simp)).val * (y.val[5]'(by simp)).val ∧ (x.val[5]'(by simp)).val * (y.val[5]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 5 (by omega); simpa [getElem!_pos, show 5 < x.val.length by simp, show 5 < y.val.length by simp] using this
  have p6 : -(3 * 2 ^ 57) ≤ (x.val[6]'(by simp)).val * (y.val[6]'(by simp)).val ∧ (x.val[6]'(by simp)).val * (y.val[6]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 6 (by omega); simpa [getElem!_pos, show 6 < x.val.length by simp, show 6 < y.val.length by simp] using this
  have p7 : -(3 * 2 ^ 57) ≤ (x.val[7]'(by simp)).val * (y.val[7]'(by simp)).val ∧ (x.val[7]'(by simp)).val * (y.val[7]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 7 (by omega); simpa [getElem!_pos, show 7 < x.val.length by simp, show 7 < y.val.length by simp] using this
  have p8 : -(3 * 2 ^ 57) ≤ (x.val[8]'(by simp)).val * (y.val[8]'(by simp)).val ∧ (x.val[8]'(by simp)).val * (y.val[8]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 8 (by omega); simpa [getElem!_pos, show 8 < x.val.length by simp, show 8 < y.val.length by simp] using this
  have p9 : -(3 * 2 ^ 57) ≤ (x.val[9]'(by simp)).val * (y.val[9]'(by simp)).val ∧ (x.val[9]'(by simp)).val * (y.val[9]'(by simp)).val ≤ 3 * 2 ^ 57 := by
    have := hp 9 (by omega); simpa [getElem!_pos, show 9 < x.val.length by simp, show 9 < y.val.length by simp] using this
  unfold crypto.asymmetric.ed25519.field.arithmetic.dot
  step*
  simp [getElem!_pos]
  subst_vars
  simp only [*]
@[step] theorem dot_make_spec (x0 x1 x2 x3 x4 x5 x6 x7 x8 x9 y0 y1 y2 y3 y4 y5 y6 y7 y8 y9 : I64)
    (h0 : -(3 * 2 ^ 57) ≤ x0.val * y0.val ∧ x0.val * y0.val ≤ 3 * 2 ^ 57)
    (h1 : -(3 * 2 ^ 57) ≤ x1.val * y1.val ∧ x1.val * y1.val ≤ 3 * 2 ^ 57)
    (h2 : -(3 * 2 ^ 57) ≤ x2.val * y2.val ∧ x2.val * y2.val ≤ 3 * 2 ^ 57)
    (h3 : -(3 * 2 ^ 57) ≤ x3.val * y3.val ∧ x3.val * y3.val ≤ 3 * 2 ^ 57)
    (h4 : -(3 * 2 ^ 57) ≤ x4.val * y4.val ∧ x4.val * y4.val ≤ 3 * 2 ^ 57)
    (h5 : -(3 * 2 ^ 57) ≤ x5.val * y5.val ∧ x5.val * y5.val ≤ 3 * 2 ^ 57)
    (h6 : -(3 * 2 ^ 57) ≤ x6.val * y6.val ∧ x6.val * y6.val ≤ 3 * 2 ^ 57)
    (h7 : -(3 * 2 ^ 57) ≤ x7.val * y7.val ∧ x7.val * y7.val ≤ 3 * 2 ^ 57)
    (h8 : -(3 * 2 ^ 57) ≤ x8.val * y8.val ∧ x8.val * y8.val ≤ 3 * 2 ^ 57)
    (h9 : -(3 * 2 ^ 57) ≤ x9.val * y9.val ∧ x9.val * y9.val ≤ 3 * 2 ^ 57) :
    crypto.asymmetric.ed25519.field.arithmetic.dot (Array.make 10#usize [x0, x1, x2, x3, x4, x5, x6, x7, x8, x9])
      (Array.make 10#usize [y0, y1, y2, y3, y4, y5, y6, y7, y8, y9])
      ⦃ r => r.val = x0.val * y0.val + x1.val * y1.val + x2.val * y2.val + x3.val * y3.val + x4.val * y4.val + x5.val * y5.val + x6.val * y6.val + x7.val * y7.val + x8.val * y8.val + x9.val * y9.val ∧ -2 ^ 62 ≤ r.val ∧ r.val ≤ 2 ^ 62 ⦄ := by
  apply WP.spec_mono (dot_spec _ _ ?_)
  · intro r hr
    simp only [Array.make] at hr
    simp [getElem!_pos] at hr
    refine ⟨hr, ?_, ?_⟩ <;> omega
  · intro j hj
    rcases (show j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 by omega) with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simpa [Array.make, getElem!_pos]

@[step] theorem carry_make_spec (c0 c1 c2 c3 c4 c5 c6 c7 c8 c9 : I64)
    (h0 : -2 ^ 62 ≤ c0.val ∧ c0.val ≤ 2 ^ 62)
    (h1 : -2 ^ 62 ≤ c1.val ∧ c1.val ≤ 2 ^ 62)
    (h2 : -2 ^ 62 ≤ c2.val ∧ c2.val ≤ 2 ^ 62)
    (h3 : -2 ^ 62 ≤ c3.val ∧ c3.val ≤ 2 ^ 62)
    (h4 : -2 ^ 62 ≤ c4.val ∧ c4.val ≤ 2 ^ 62)
    (h5 : -2 ^ 62 ≤ c5.val ∧ c5.val ≤ 2 ^ 62)
    (h6 : -2 ^ 62 ≤ c6.val ∧ c6.val ≤ 2 ^ 62)
    (h7 : -2 ^ 62 ≤ c7.val ∧ c7.val ≤ 2 ^ 62)
    (h8 : -2 ^ 62 ≤ c8.val ∧ c8.val ≤ 2 ^ 62)
    (h9 : -2 ^ 62 ≤ c9.val ∧ c9.val ≤ 2 ^ 62) :
    crypto.asymmetric.ed25519.field.carry.fe_carry (Array.make 10#usize [c0, c1, c2, c3, c4, c5, c6, c7, c8, c9])
      ⦃ r => feV r % P = (c0.val * 2 ^ 0 + c1.val * 2 ^ 26 + c2.val * 2 ^ 51 + c3.val * 2 ^ 77 + c4.val * 2 ^ 102 + c5.val * 2 ^ 128 + c6.val * 2 ^ 153 + c7.val * 2 ^ 179 + c8.val * 2 ^ 204 + c9.val * 2 ^ 230) % P ∧ Tight r ⦄ := by
  apply WP.spec_mono (fe_carry_spec _ ?_)
  · intro r hr
    simpa [cV, Array.make, getElem!_pos] using hr
  · intro j hj
    rcases (show j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 by omega) with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simpa [Array.make, getElem!_pos]

/-- The products `fe_mul` forms: a limb, doubled at most, times a limb, times 19
    at most. -/
theorem mul_fit (x y : Int) (hx : -(3 * 2 ^ 26) ≤ x ∧ x ≤ 3 * 2 ^ 26) (hy : -(57 * 2 ^ 25) ≤ y ∧ y ≤ 57 * 2 ^ 25) :
    -(3 * 2 ^ 57) ≤ x * y ∧ x * y ≤ 3 * 2 ^ 57 := by
  have ax : |x| ≤ 3 * 2 ^ 26 := abs_le.mpr ⟨by omega, by omega⟩
  have ay : |y| ≤ 57 * 2 ^ 25 := abs_le.mpr ⟨by omega, by omega⟩
  have hb := mul_le_mul ax ay (abs_nonneg y) (by norm_num)
  rw [← abs_mul] at hb
  exact abs_le.mp (le_trans hb (by norm_num))

/-- ref10 product schedule: the ten limb sums of `fe_mul` give the product of the
    two values up to a multiple of p. -/
theorem mul_poly (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 b0 b1 b2 b3 b4 b5 b6 b7 b8 b9 : Int) :
    ∃ K, (a0 + a1 * 2 ^ 26 + a2 * 2 ^ 51 + a3 * 2 ^ 77 + a4 * 2 ^ 102 + a5 * 2 ^ 128 + a6 * 2 ^ 153 + a7 * 2 ^ 179 + a8 * 2 ^ 204 + a9 * 2 ^ 230) * (b0 + b1 * 2 ^ 26 + b2 * 2 ^ 51 + b3 * 2 ^ 77 + b4 * 2 ^ 102 + b5 * 2 ^ 128 + b6 * 2 ^ 153 + b7 * 2 ^ 179 + b8 * 2 ^ 204 + b9 * 2 ^ 230) =
      (a0 * b0 + (a1 * 2) * (b9 * 19) + a2 * (b8 * 19) + (a3 * 2) * (b7 * 19) + a4 * (b6 * 19) + (a5 * 2) * (b5 * 19) + a6 * (b4 * 19) + (a7 * 2) * (b3 * 19) + a8 * (b2 * 19) + (a9 * 2) * (b1 * 19)) * 2 ^ 0 + (a0 * b1 + a1 * b0 + a2 * (b9 * 19) + a3 * (b8 * 19) + a4 * (b7 * 19) + a5 * (b6 * 19) + a6 * (b5 * 19) + a7 * (b4 * 19) + a8 * (b3 * 19) + a9 * (b2 * 19)) * 2 ^ 26 + (a0 * b2 + (a1 * 2) * b1 + a2 * b0 + (a3 * 2) * (b9 * 19) + a4 * (b8 * 19) + (a5 * 2) * (b7 * 19) + a6 * (b6 * 19) + (a7 * 2) * (b5 * 19) + a8 * (b4 * 19) + (a9 * 2) * (b3 * 19)) * 2 ^ 51 + (a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0 + a4 * (b9 * 19) + a5 * (b8 * 19) + a6 * (b7 * 19) + a7 * (b6 * 19) + a8 * (b5 * 19) + a9 * (b4 * 19)) * 2 ^ 77 + (a0 * b4 + (a1 * 2) * b3 + a2 * b2 + (a3 * 2) * b1 + a4 * b0 + (a5 * 2) * (b9 * 19) + a6 * (b8 * 19) + (a7 * 2) * (b7 * 19) + a8 * (b6 * 19) + (a9 * 2) * (b5 * 19)) * 2 ^ 102 + (a0 * b5 + a1 * b4 + a2 * b3 + a3 * b2 + a4 * b1 + a5 * b0 + a6 * (b9 * 19) + a7 * (b8 * 19) + a8 * (b7 * 19) + a9 * (b6 * 19)) * 2 ^ 128 + (a0 * b6 + (a1 * 2) * b5 + a2 * b4 + (a3 * 2) * b3 + a4 * b2 + (a5 * 2) * b1 + a6 * b0 + (a7 * 2) * (b9 * 19) + a8 * (b8 * 19) + (a9 * 2) * (b7 * 19)) * 2 ^ 153 + (a0 * b7 + a1 * b6 + a2 * b5 + a3 * b4 + a4 * b3 + a5 * b2 + a6 * b1 + a7 * b0 + a8 * (b9 * 19) + a9 * (b8 * 19)) * 2 ^ 179 + (a0 * b8 + (a1 * 2) * b7 + a2 * b6 + (a3 * 2) * b5 + a4 * b4 + (a5 * 2) * b3 + a6 * b2 + (a7 * 2) * b1 + a8 * b0 + (a9 * 2) * (b9 * 19)) * 2 ^ 204 + (a0 * b9 + a1 * b8 + a2 * b7 + a3 * b6 + a4 * b5 + a5 * b4 + a6 * b3 + a7 * b2 + a8 * b1 + a9 * b0) * 2 ^ 230 + P * K :=
  ⟨2 * a1 * b9 + 1 * a2 * b8 + 67108864 * a2 * b9 + 2 * a3 * b7 + 67108864 * a3 * b8 + 4503599627370496 * a3 * b9 + 1 * a4 * b6 + 67108864 * a4 * b7 + 2251799813685248 * a4 * b8 + 151115727451828646838272 * a4 * b9 + 2 * a5 * b5 + 67108864 * a5 * b6 + 4503599627370496 * a5 * b7 + 151115727451828646838272 * a5 * b8 + 10141204801825835211973625643008 * a5 * b9 + 1 * a6 * b4 + 67108864 * a6 * b5 + 2251799813685248 * a6 * b6 + 151115727451828646838272 * a6 * b7 + 5070602400912917605986812821504 * a6 * b8 + 340282366920938463463374607431768211456 * a6 * b9 + 2 * a7 * b3 + 67108864 * a7 * b4 + 4503599627370496 * a7 * b5 + 151115727451828646838272 * a7 * b6 + 10141204801825835211973625643008 * a7 * b7 + 340282366920938463463374607431768211456 * a7 * b8 + 22835963083295358096932575511191922182123945984 * a7 * b9 + 1 * a8 * b2 + 67108864 * a8 * b3 + 2251799813685248 * a8 * b4 + 151115727451828646838272 * a8 * b5 + 5070602400912917605986812821504 * a8 * b6 + 340282366920938463463374607431768211456 * a8 * b7 + 11417981541647679048466287755595961091061972992 * a8 * b8 + 766247770432944429179173513575154591809369561091801088 * a8 * b9 + 2 * a9 * b1 + 67108864 * a9 * b2 + 4503599627370496 * a9 * b3 + 151115727451828646838272 * a9 * b4 + 10141204801825835211973625643008 * a9 * b5 + 340282366920938463463374607431768211456 * a9 * b6 + 22835963083295358096932575511191922182123945984 * a9 * b7 + 766247770432944429179173513575154591809369561091801088 * a9 * b8 + 51422017416287688817342786954917203280710495801049370729644032 * a9 * b9, by unfold P; ring⟩

set_option maxHeartbeats 8000000 in
theorem fe_mul_spec (a b : Fe) (ha : Fit a) (hb : Fit b) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r => feV r % P = feV a * feV b % P ∧ Tight r ⦄ := by
  have fa0 : -(3 * 2 ^ 25) ≤ (a.val[0]'(by simp)).val ∧ (a.val[0]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 0 (by omega); simpa [getElem!_pos, show 0 < a.val.length by simp] using this
  have fb0 : -(3 * 2 ^ 25) ≤ (b.val[0]'(by simp)).val ∧ (b.val[0]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 0 (by omega); simpa [getElem!_pos, show 0 < b.val.length by simp] using this
  have fa1 : -(3 * 2 ^ 25) ≤ (a.val[1]'(by simp)).val ∧ (a.val[1]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 1 (by omega); simpa [getElem!_pos, show 1 < a.val.length by simp] using this
  have fb1 : -(3 * 2 ^ 25) ≤ (b.val[1]'(by simp)).val ∧ (b.val[1]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 1 (by omega); simpa [getElem!_pos, show 1 < b.val.length by simp] using this
  have fa2 : -(3 * 2 ^ 25) ≤ (a.val[2]'(by simp)).val ∧ (a.val[2]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 2 (by omega); simpa [getElem!_pos, show 2 < a.val.length by simp] using this
  have fb2 : -(3 * 2 ^ 25) ≤ (b.val[2]'(by simp)).val ∧ (b.val[2]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 2 (by omega); simpa [getElem!_pos, show 2 < b.val.length by simp] using this
  have fa3 : -(3 * 2 ^ 25) ≤ (a.val[3]'(by simp)).val ∧ (a.val[3]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 3 (by omega); simpa [getElem!_pos, show 3 < a.val.length by simp] using this
  have fb3 : -(3 * 2 ^ 25) ≤ (b.val[3]'(by simp)).val ∧ (b.val[3]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 3 (by omega); simpa [getElem!_pos, show 3 < b.val.length by simp] using this
  have fa4 : -(3 * 2 ^ 25) ≤ (a.val[4]'(by simp)).val ∧ (a.val[4]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 4 (by omega); simpa [getElem!_pos, show 4 < a.val.length by simp] using this
  have fb4 : -(3 * 2 ^ 25) ≤ (b.val[4]'(by simp)).val ∧ (b.val[4]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 4 (by omega); simpa [getElem!_pos, show 4 < b.val.length by simp] using this
  have fa5 : -(3 * 2 ^ 25) ≤ (a.val[5]'(by simp)).val ∧ (a.val[5]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 5 (by omega); simpa [getElem!_pos, show 5 < a.val.length by simp] using this
  have fb5 : -(3 * 2 ^ 25) ≤ (b.val[5]'(by simp)).val ∧ (b.val[5]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 5 (by omega); simpa [getElem!_pos, show 5 < b.val.length by simp] using this
  have fa6 : -(3 * 2 ^ 25) ≤ (a.val[6]'(by simp)).val ∧ (a.val[6]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 6 (by omega); simpa [getElem!_pos, show 6 < a.val.length by simp] using this
  have fb6 : -(3 * 2 ^ 25) ≤ (b.val[6]'(by simp)).val ∧ (b.val[6]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 6 (by omega); simpa [getElem!_pos, show 6 < b.val.length by simp] using this
  have fa7 : -(3 * 2 ^ 25) ≤ (a.val[7]'(by simp)).val ∧ (a.val[7]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 7 (by omega); simpa [getElem!_pos, show 7 < a.val.length by simp] using this
  have fb7 : -(3 * 2 ^ 25) ≤ (b.val[7]'(by simp)).val ∧ (b.val[7]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 7 (by omega); simpa [getElem!_pos, show 7 < b.val.length by simp] using this
  have fa8 : -(3 * 2 ^ 25) ≤ (a.val[8]'(by simp)).val ∧ (a.val[8]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 8 (by omega); simpa [getElem!_pos, show 8 < a.val.length by simp] using this
  have fb8 : -(3 * 2 ^ 25) ≤ (b.val[8]'(by simp)).val ∧ (b.val[8]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 8 (by omega); simpa [getElem!_pos, show 8 < b.val.length by simp] using this
  have fa9 : -(3 * 2 ^ 25) ≤ (a.val[9]'(by simp)).val ∧ (a.val[9]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := ha 9 (by omega); simpa [getElem!_pos, show 9 < a.val.length by simp] using this
  have fb9 : -(3 * 2 ^ 25) ≤ (b.val[9]'(by simp)).val ∧ (b.val[9]'(by simp)).val ≤ 3 * 2 ^ 25 := by
    have := hb 9 (by omega); simpa [getElem!_pos, show 9 < b.val.length by simp] using this
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_mul
  step*
  all_goals
    have ea0 : a0.val = (a.val[0]'(by simp)).val := by rw [a0_post, i_post]
    have eb0 : b0.val = (b.val[0]'(by simp)).val := by rw [b0_post, i10_post]
    have ea1 : a1.val = (a.val[1]'(by simp)).val := by rw [a1_post, i1_post]
    have eb1 : b1.val = (b.val[1]'(by simp)).val := by rw [b1_post, i11_post]
    have ea2 : a2.val = (a.val[2]'(by simp)).val := by rw [a2_post, i2_post]
    have eb2 : b2.val = (b.val[2]'(by simp)).val := by rw [b2_post, i12_post]
    have ea3 : a3.val = (a.val[3]'(by simp)).val := by rw [a3_post, i3_post]
    have eb3 : b3.val = (b.val[3]'(by simp)).val := by rw [b3_post, i13_post]
    have ea4 : a4.val = (a.val[4]'(by simp)).val := by rw [a4_post, i4_post]
    have eb4 : b4.val = (b.val[4]'(by simp)).val := by rw [b4_post, i14_post]
    have ea5 : a5.val = (a.val[5]'(by simp)).val := by rw [a5_post, i5_post]
    have eb5 : b5.val = (b.val[5]'(by simp)).val := by rw [b5_post, i15_post]
    have ea6 : a6.val = (a.val[6]'(by simp)).val := by rw [a6_post, i6_post]
    have eb6 : b6.val = (b.val[6]'(by simp)).val := by rw [b6_post, i16_post]
    have ea7 : a7.val = (a.val[7]'(by simp)).val := by rw [a7_post, i7_post]
    have eb7 : b7.val = (b.val[7]'(by simp)).val := by rw [b7_post, i17_post]
    have ea8 : a8.val = (a.val[8]'(by simp)).val := by rw [a8_post, i8_post]
    have eb8 : b8.val = (b.val[8]'(by simp)).val := by rw [b8_post, i18_post]
    have ea9 : a9.val = (a.val[9]'(by simp)).val := by rw [a9_post, i9_post]
    have eb9 : b9.val = (b.val[9]'(by simp)).val := by rw [b9_post, i19_post]
    first
    | (apply mul_fit <;> omega)
    | omega
    | (refine ⟨?_, r_post2⟩
       have ga0 : (a.val[0]!).val = a0.val := by rw [ea0]; simp [getElem!_pos]
       have gb0 : (b.val[0]!).val = b0.val := by rw [eb0]; simp [getElem!_pos]
       have ga1 : (a.val[1]!).val = a1.val := by rw [ea1]; simp [getElem!_pos]
       have gb1 : (b.val[1]!).val = b1.val := by rw [eb1]; simp [getElem!_pos]
       have ga2 : (a.val[2]!).val = a2.val := by rw [ea2]; simp [getElem!_pos]
       have gb2 : (b.val[2]!).val = b2.val := by rw [eb2]; simp [getElem!_pos]
       have ga3 : (a.val[3]!).val = a3.val := by rw [ea3]; simp [getElem!_pos]
       have gb3 : (b.val[3]!).val = b3.val := by rw [eb3]; simp [getElem!_pos]
       have ga4 : (a.val[4]!).val = a4.val := by rw [ea4]; simp [getElem!_pos]
       have gb4 : (b.val[4]!).val = b4.val := by rw [eb4]; simp [getElem!_pos]
       have ga5 : (a.val[5]!).val = a5.val := by rw [ea5]; simp [getElem!_pos]
       have gb5 : (b.val[5]!).val = b5.val := by rw [eb5]; simp [getElem!_pos]
       have ga6 : (a.val[6]!).val = a6.val := by rw [ea6]; simp [getElem!_pos]
       have gb6 : (b.val[6]!).val = b6.val := by rw [eb6]; simp [getElem!_pos]
       have ga7 : (a.val[7]!).val = a7.val := by rw [ea7]; simp [getElem!_pos]
       have gb7 : (b.val[7]!).val = b7.val := by rw [eb7]; simp [getElem!_pos]
       have ga8 : (a.val[8]!).val = a8.val := by rw [ea8]; simp [getElem!_pos]
       have gb8 : (b.val[8]!).val = b8.val := by rw [eb8]; simp [getElem!_pos]
       have ga9 : (a.val[9]!).val = a9.val := by rw [ea9]; simp [getElem!_pos]
       have gb9 : (b.val[9]!).val = b9.val := by rw [eb9]; simp [getElem!_pos]
       obtain ⟨K, hK⟩ := mul_poly a0.val a1.val a2.val a3.val a4.val a5.val a6.val a7.val a8.val a9.val b0.val b1.val b2.val b3.val b4.val b5.val b6.val b7.val b8.val b9.val
       rw [r_post1]
       simp only [feV, ga0, ga1, ga2, ga3, ga4, ga5, ga6, ga7, ga8, ga9, gb0, gb1, gb2, gb3, gb4, gb5, gb6, gb7, gb8, gb9]
       show Int.ModEq P _ _
       refine Int.modEq_iff_dvd.mpr ⟨K, ?_⟩
       rw [c0_post1, c1_post1, c2_post1, c3_post1, c4_post1, c5_post1, c6_post1, c7_post1, c8_post1, c9_post1]
       simp only [b1_19_post, b2_19_post, b3_19_post, b4_19_post, b5_19_post, b6_19_post, b7_19_post, b8_19_post, b9_19_post, a1_2_post, a3_2_post, a5_2_post, a7_2_post, a9_2_post]
       linear_combination hK)

theorem fe_sq_spec (a : Fe) (ha : Fit a) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq a ⦃ r => feV r % P = feV a * feV a % P ∧ Tight r ⦄ := by
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_sq
  exact fe_mul_spec a a ha ha

#print axioms fe_mul_spec
#print axioms fe_sq_spec

end NonosExtraction.FieldMul
