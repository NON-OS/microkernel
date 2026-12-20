/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The field decoder of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/field/serialize.rs.

`fe_frombytes_spec`: for any 32 bytes, `fe_frombytes` never fails, and its
limbs denote the little-endian value of the low 255 bits modulo p, each
limb within 2^25 of zero. The top bit is dropped, as the point decoder
reads it as the sign of x.

The proof reads each limb out of the byte loads (`load3_spec`,
`load4_spec`) and then follows the carry chain as one integer lemma
(`frombytes_chain`), whose hypotheses take the exact shapes the extracted
steps leave, so each is discharged by assumption.
-/
import NonosExtraction.ModCryptoAsymmetricEd25519FieldSerialize.Funs
import NonosExtraction.FieldMulRefinement

open Aeneas Aeneas.Std Result
open nonos_m_crypto_asymmetric_ed25519_field_serialize

namespace NonosExtraction.FieldSerialize
open NonosExtraction.FieldTobytes NonosExtraction.FieldMul

@[step] theorem u8_to_i64 (x : U8) : lift (UScalar.hcast .I64 x) ⦃ r => r.val = x.val ⦄ :=
  UScalar.hcast_inBounds_spec .I64 x (by scalar_tac)

theorem i64_or_low (a b : I64) (n : Nat) (hn : n ≤ 32) (ha : 0 ≤ a.val ∧ a.val < 2 ^ n)
    (hb : 0 ≤ b.val ∧ b.val < 2 ^ 62) (hd : b.val % 2 ^ n = 0) :
    lift (a ||| b) ⦃ r => r.val = a.val + b.val ⦄ := by
  simp only [lift, WP.spec_ok]
  obtain ⟨ea, -⟩ := i64_nonneg a ha.1
  obtain ⟨eb, -⟩ := i64_nonneg b hb.1
  have hdn : b.bv.toNat % 2 ^ n = 0 := by
    have := hd; rw [eb] at this; exact_mod_cast this
  have han : a.bv.toNat < 2 ^ n := by exact_mod_cast (ea ▸ ha.2)
  have hor : (a ||| b).bv.toNat = a.bv.toNat + b.bv.toNat := by
    show (a.bv ||| b.bv).toNat = _
    rw [BitVec.toNat_or]
    obtain ⟨c, hc⟩ := Nat.dvd_of_mod_eq_zero hdn
    rw [hc, Nat.mul_comm, ← Nat.shiftLeft_eq, Nat.or_comm, ← Nat.shiftLeft_add_eq_or_of_lt han]
    omega
  have h32 : 2 ^ n ≤ 2 ^ 32 := Nat.pow_le_pow_right (by omega) hn
  have hs := i64_small (a ||| b) (by rw [hor]; omega)
  rw [hs, hor]; push_cast; omega

theorem or_eq (a b : I64) (n : Nat) (hn : n ≤ 32) (ha : 0 ≤ a.val ∧ a.val < 2 ^ n)
    (hb : 0 ≤ b.val ∧ b.val < 2 ^ 62) (hd : b.val % 2 ^ n = 0) : (a ||| b).val = a.val + b.val := by
  have := i64_or_low a b n hn ha hb hd
  simpa [lift, WP.spec_ok] using this

abbrev byte (s : List U8) (k : Nat) : Int := (s[k]!).val

@[step] theorem load3_spec (sl : Slice U8) (h : sl.length = 3) :
    crypto.asymmetric.ed25519.field.serialize.load3 sl ⦃ r =>
      r.val = byte sl.val 0 + 2 ^ 8 * byte sl.val 1 + 2 ^ 16 * byte sl.val 2 ⦄ := by
  unfold crypto.asymmetric.ed25519.field.serialize.load3
  step*
  simp only [show I32.toNat 8#i32 = 8 from rfl, show I32.toNat 16#i32 = 16 from rfl] at *
  have u0 : i.val ≤ 255 := by scalar_tac
  have u1 : i2.val ≤ 255 := by scalar_tac
  have u2 : i6.val ≤ 255 := by scalar_tac
  have e5 : i5.val = i1.val + i4.val := by
    rw [i5_post1]; exact or_eq i1 i4 8 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  rw [or_eq i5 i8 16 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)]
  have hl : sl.val.length = 3 := h
  have g0 : (sl.val[0]!).val = i.val := by rw [i_post]; simp [getElem!_pos, hl]
  have g1 : (sl.val[1]!).val = i2.val := by rw [i2_post]; simp [getElem!_pos, hl]
  have g2 : (sl.val[2]!).val = i6.val := by rw [i6_post]; simp [getElem!_pos, hl]
  simp only [byte, g0, g1, g2]
  omega

@[step] theorem load4_spec (sl : Slice U8) (h : sl.length = 4) :
    crypto.asymmetric.ed25519.field.serialize.load4 sl ⦃ r =>
      r.val = byte sl.val 0 + 2 ^ 8 * byte sl.val 1 + 2 ^ 16 * byte sl.val 2 + 2 ^ 24 * byte sl.val 3 ⦄ := by
  unfold crypto.asymmetric.ed25519.field.serialize.load4
  step*
  simp only [show I32.toNat 8#i32 = 8 from rfl, show I32.toNat 16#i32 = 16 from rfl,
    show I32.toNat 24#i32 = 24 from rfl] at *
  have u0 : i.val ≤ 255 := by scalar_tac
  have u1 : i2.val ≤ 255 := by scalar_tac
  have u2 : i6.val ≤ 255 := by scalar_tac
  have u3 : i10.val ≤ 255 := by scalar_tac
  have e5 : i5.val = i1.val + i4.val := by
    rw [i5_post1]; exact or_eq i1 i4 8 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have e9 : i9.val = i5.val + i8.val := by
    rw [i9_post1]; exact or_eq i5 i8 16 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  rw [or_eq i9 i12 24 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)]
  have hl : sl.val.length = 4 := h
  have g0 : (sl.val[0]!).val = i.val := by rw [i_post]; simp [getElem!_pos, hl]
  have g1 : (sl.val[1]!).val = i2.val := by rw [i2_post]; simp [getElem!_pos, hl]
  have g2 : (sl.val[2]!).val = i6.val := by rw [i6_post]; simp [getElem!_pos, hl]
  have g3 : (sl.val[3]!).val = i10.val := by rw [i10_post]; simp [getElem!_pos, hl]
  simp only [byte, g0, g1, g2, g3]
  omega

@[step] theorem i64_and_low23 (x m : I64) (hm : m.val = 2 ^ 23 - 1) :
    lift (x &&& m) ⦃ r => r.val = x.val % 2 ^ 23 ⦄ := by
  simp only [lift, WP.spec_ok]
  have hm' := (i64_nonneg m (by omega)).1
  have hmn : m.bv.toNat = 2 ^ 23 - 1 := by omega
  have hr : (x &&& m).bv.toNat = x.bv.toNat % 2 ^ 23 := by
    show (x.bv &&& m.bv).toNat = _
    rw [BitVec.toNat_and, hmn, Nat.and_two_pow_sub_one_eq_mod]
  have hs := i64_small (x &&& m) (by rw [hr]; omega)
  rw [hs, hr, i64_emod x 23 (by omega)]

theorem byte_slice (l : List U8) (a b k : Nat) (h : a + k < b) (hb : b ≤ l.length) :
    byte (l.slice a b) k = byte l (a + k) := by
  simp only [byte, List.slice]
  rw [getElem!_pos _ _ (by simp; omega), getElem!_pos _ _ (by omega)]
  simp

theorem byte_bound (l : List U8) (k : Nat) : 0 ≤ byte l k ∧ byte l k ≤ 255 := by
  simp only [byte]; constructor <;> scalar_tac

theorem leval_sum (l : List U8) :
    leval l = ∑ k ∈ Finset.range l.length, byte l k * 2 ^ (8 * k) := by
  induction l with
  | nil => simp [leval]
  | cons b bs ih =>
    rw [List.length_cons, Finset.sum_range_succ', leval, ih, Finset.mul_sum]
    simp only [byte, List.getElem!_cons_zero, List.getElem!_cons_succ, mul_zero, pow_zero, mul_one]
    rw [add_comm]
    congr 1
    refine Finset.sum_congr rfl fun k _ => ?_
    rw [show 8 * (k + 1) = 8 * k + 8 by ring, pow_add]; ring

/-- The loads and carry chain of `fe_frombytes` over the integers, one
    hypothesis per step in the shape its specification gives. -/
theorem frombytes_chain (b0 b1 b2 b3 b4 b5 b6 b7 b8 b9 b10 b11 b12 b13 b14 b15 b16 b17 b18 b19 b20 b21 b22 b23 b24 b25 b26 b27 b28 b29 b30 b31 h0 i i1 i2 i3 h5 i4 i5 i6 i7 i8 i10 i11 h01 h91 i13 h21 h11 i15 h41 h31 i17 h61 h51 i19 h81 h71 i22 h12 h02 i24 h32 h22 i26 h52 h42 i28 h72 h62 i30 h92 h82 h1 h2 h3 h4 h6 h7 h8 h9 i9 carry i12 carry1 i14 carry2 i16 carry3 i18 carry4 i20 i21 carry5 i23 carry6 i25 carry7 i27 carry8 i29 carry9 i31 : Int)
    (w0 : 0 ≤ b0 ∧ b0 ≤ 255)
    (w1 : 0 ≤ b1 ∧ b1 ≤ 255)
    (w2 : 0 ≤ b2 ∧ b2 ≤ 255)
    (w3 : 0 ≤ b3 ∧ b3 ≤ 255)
    (w4 : 0 ≤ b4 ∧ b4 ≤ 255)
    (w5 : 0 ≤ b5 ∧ b5 ≤ 255)
    (w6 : 0 ≤ b6 ∧ b6 ≤ 255)
    (w7 : 0 ≤ b7 ∧ b7 ≤ 255)
    (w8 : 0 ≤ b8 ∧ b8 ≤ 255)
    (w9 : 0 ≤ b9 ∧ b9 ≤ 255)
    (w10 : 0 ≤ b10 ∧ b10 ≤ 255)
    (w11 : 0 ≤ b11 ∧ b11 ≤ 255)
    (w12 : 0 ≤ b12 ∧ b12 ≤ 255)
    (w13 : 0 ≤ b13 ∧ b13 ≤ 255)
    (w14 : 0 ≤ b14 ∧ b14 ≤ 255)
    (w15 : 0 ≤ b15 ∧ b15 ≤ 255)
    (w16 : 0 ≤ b16 ∧ b16 ≤ 255)
    (w17 : 0 ≤ b17 ∧ b17 ≤ 255)
    (w18 : 0 ≤ b18 ∧ b18 ≤ 255)
    (w19 : 0 ≤ b19 ∧ b19 ≤ 255)
    (w20 : 0 ≤ b20 ∧ b20 ≤ 255)
    (w21 : 0 ≤ b21 ∧ b21 ≤ 255)
    (w22 : 0 ≤ b22 ∧ b22 ≤ 255)
    (w23 : 0 ≤ b23 ∧ b23 ≤ 255)
    (w24 : 0 ≤ b24 ∧ b24 ≤ 255)
    (w25 : 0 ≤ b25 ∧ b25 ≤ 255)
    (w26 : 0 ≤ b26 ∧ b26 ≤ 255)
    (w27 : 0 ≤ b27 ∧ b27 ≤ 255)
    (w28 : 0 ≤ b28 ∧ b28 ≤ 255)
    (e_h0 : h0 = b0 + 2 ^ 8 * b1 + 2 ^ 16 * b2 + 2 ^ 24 * b3)
    (e_i : i = b4 + 2 ^ 8 * b5 + 2 ^ 16 * b6)
    (e_i1 : i1 = b7 + 2 ^ 8 * b8 + 2 ^ 16 * b9)
    (e_i2 : i2 = b10 + 2 ^ 8 * b11 + 2 ^ 16 * b12)
    (e_i3 : i3 = b13 + 2 ^ 8 * b14 + 2 ^ 16 * b15)
    (e_h5 : h5 = b16 + 2 ^ 8 * b17 + 2 ^ 16 * b18 + 2 ^ 24 * b19)
    (e_i4 : i4 = b20 + 2 ^ 8 * b21 + 2 ^ 16 * b22)
    (e_i5 : i5 = b23 + 2 ^ 8 * b24 + 2 ^ 16 * b25)
    (e_i6 : i6 = b26 + 2 ^ 8 * b27 + 2 ^ 16 * b28)
    (e_i7 : i7 = b29 + 2 ^ 8 * b30 + 2 ^ 16 * b31)
    (i8_post : i8 = i7 % 2 ^ 23)
    (i10_post : i10 = h9 + i9)
    (i11_post : i11 = carry * 19)
    (h01_post : h01 = h0 + i11)
    (h91_post : h91 = h9 - i12)
    (i13_post : i13 = h1 + i9)
    (h21_post : h21 = h2 + carry1)
    (h11_post : h11 = h1 - i14)
    (i15_post : i15 = h3 + i9)
    (h41_post : h41 = h4 + carry2)
    (h31_post : h31 = h3 - i16)
    (i17_post : i17 = h5 + i9)
    (h61_post : h61 = h6 + carry3)
    (h51_post : h51 = h5 - i18)
    (i19_post : i19 = h7 + i9)
    (h81_post : h81 = h8 + carry4)
    (h71_post : h71 = h7 - i20)
    (i22_post : i22 = h01 + i21)
    (h12_post : h12 = h11 + carry5)
    (h02_post : h02 = h01 - i23)
    (i24_post : i24 = h21 + i21)
    (h32_post : h32 = h31 + carry6)
    (h22_post : h22 = h21 - i25)
    (i26_post : i26 = h41 + i21)
    (h52_post : h52 = h51 + carry7)
    (h42_post : h42 = h41 - i27)
    (i28_post : i28 = h61 + i21)
    (h72_post : h72 = h71 + carry8)
    (h62_post : h62 = h61 - i29)
    (i30_post : i30 = h81 + i21)
    (h92_post : h92 = h91 + carry9)
    (h82_post : h82 = h81 - i31)
    (h1_post : h1 = i * 2 ^ 6)
    (h2_post : h2 = i1 * 2 ^ 5)
    (h3_post : h3 = i2 * 2 ^ 3)
    (h4_post : h4 = i3 * 2 ^ 2)
    (h6_post : h6 = i4 * 2 ^ 7)
    (h7_post : h7 = i5 * 2 ^ 5)
    (h8_post : h8 = i6 * 2 ^ 4)
    (h9_post : h9 = i8 * 2 ^ 2)
    (i9_post : i9 = 2 ^ 24)
    (carry_post : carry = i10 / 2 ^ 25)
    (i12_post : i12 = carry * 2 ^ 25)
    (carry1_post : carry1 = i13 / 2 ^ 25)
    (i14_post : i14 = carry1 * 2 ^ 25)
    (carry2_post : carry2 = i15 / 2 ^ 25)
    (i16_post : i16 = carry2 * 2 ^ 25)
    (carry3_post : carry3 = i17 / 2 ^ 25)
    (i18_post : i18 = carry3 * 2 ^ 25)
    (carry4_post : carry4 = i19 / 2 ^ 25)
    (i20_post : i20 = carry4 * 2 ^ 25)
    (i21_post : i21 = 2 ^ 25)
    (carry5_post : carry5 = i22 / 2 ^ 26)
    (i23_post : i23 = carry5 * 2 ^ 26)
    (carry6_post : carry6 = i24 / 2 ^ 26)
    (i25_post : i25 = carry6 * 2 ^ 26)
    (carry7_post : carry7 = i26 / 2 ^ 26)
    (i27_post : i27 = carry7 * 2 ^ 26)
    (carry8_post : carry8 = i28 / 2 ^ 26)
    (i29_post : i29 = carry8 * 2 ^ 26)
    (carry9_post : carry9 = i30 / 2 ^ 26)
    (i31_post : i31 = carry9 * 2 ^ 26)
    : h02 * 2 ^ 0 + h12 * 2 ^ 26 + h22 * 2 ^ 51 + h32 * 2 ^ 77 + h42 * 2 ^ 102 + h52 * 2 ^ 128 + h62 * 2 ^ 153 + h72 * 2 ^ 179 + h82 * 2 ^ 204 + h92 * 2 ^ 230 = (b0 * 2 ^ 0 + b1 * 2 ^ 8 + b2 * 2 ^ 16 + b3 * 2 ^ 24 + b4 * 2 ^ 32 + b5 * 2 ^ 40 + b6 * 2 ^ 48 + b7 * 2 ^ 56 + b8 * 2 ^ 64 + b9 * 2 ^ 72 + b10 * 2 ^ 80 + b11 * 2 ^ 88 + b12 * 2 ^ 96 + b13 * 2 ^ 104 + b14 * 2 ^ 112 + b15 * 2 ^ 120 + b16 * 2 ^ 128 + b17 * 2 ^ 136 + b18 * 2 ^ 144 + b19 * 2 ^ 152 + b20 * 2 ^ 160 + b21 * 2 ^ 168 + b22 * 2 ^ 176 + b23 * 2 ^ 184 + b24 * 2 ^ 192 + b25 * 2 ^ 200 + b26 * 2 ^ 208 + b27 * 2 ^ 216 + b28 * 2 ^ 224 + b29 * 2 ^ 232 + b30 * 2 ^ 240 + b31 * 2 ^ 248) % 2 ^ 255 - carry * (2 ^ 255 - 19) ∧
      (-2 ^ 25 ≤ h02 ∧ h02 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h12 ∧ h12 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h22 ∧ h22 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h32 ∧ h32 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h42 ∧ h42 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h52 ∧ h52 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h62 ∧ h62 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h72 ∧ h72 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h82 ∧ h82 ≤ 2 ^ 25 ∧ -2 ^ 25 ≤ h92 ∧ h92 ≤ 2 ^ 25) := by
  subst i8 i10 i11 h01 h91 i13 h21 h11 i15 h41 h31 i17 h61 h51 i19 h81 h71 i22 h12 h02 i24 h32 h22 i26 h52 h42 i28 h72 h62 i30 h92 h82 h1 h2 h3 h4 h6 h7 h8 h9 i9 carry i12 carry1 i14 carry2 i16 carry3 i18 carry4 i20 i21 carry5 i23 carry6 i25 carry7 i27 carry8 i29 carry9 i31
  subst h0 i i1 i2 i3 h5 i4 i5 i6 i7
  omega

attribute [-step] NonosExtraction.FieldTobytes.i64_and_mask

set_option maxHeartbeats 4000000 in
theorem fe_frombytes_spec (s : Array U8 32#usize) :
    crypto.asymmetric.ed25519.field.serialize.fe_frombytes s ⦃ r =>
      feV r % P = leval s.val % 2 ^ 255 % P ∧ Tight r ⦄ := by
  have hs : s.val.length = 32 := by simp
  have hle : leval s.val = byte s.val 0 * 2 ^ 0 + byte s.val 1 * 2 ^ 8 + byte s.val 2 * 2 ^ 16 + byte s.val 3 * 2 ^ 24 + byte s.val 4 * 2 ^ 32 + byte s.val 5 * 2 ^ 40 + byte s.val 6 * 2 ^ 48 + byte s.val 7 * 2 ^ 56 + byte s.val 8 * 2 ^ 64 + byte s.val 9 * 2 ^ 72 + byte s.val 10 * 2 ^ 80 + byte s.val 11 * 2 ^ 88 + byte s.val 12 * 2 ^ 96 + byte s.val 13 * 2 ^ 104 + byte s.val 14 * 2 ^ 112 + byte s.val 15 * 2 ^ 120 + byte s.val 16 * 2 ^ 128 + byte s.val 17 * 2 ^ 136 + byte s.val 18 * 2 ^ 144 + byte s.val 19 * 2 ^ 152 + byte s.val 20 * 2 ^ 160 + byte s.val 21 * 2 ^ 168 + byte s.val 22 * 2 ^ 176 + byte s.val 23 * 2 ^ 184 + byte s.val 24 * 2 ^ 192 + byte s.val 25 * 2 ^ 200 + byte s.val 26 * 2 ^ 208 + byte s.val 27 * 2 ^ 216 + byte s.val 28 * 2 ^ 224 + byte s.val 29 * 2 ^ 232 + byte s.val 30 * 2 ^ 240 + byte s.val 31 * 2 ^ 248 := by
    rw [leval_sum, hs]; simp [Finset.sum_range_succ]
  have hts : s.to_slice.val.length = 32 := by simp [Array.to_slice]
  unfold crypto.asymmetric.ed25519.field.serialize.fe_frombytes
  step*
  all_goals
    simp only [show I32.toNat 2#i32 = 2 from rfl, show I32.toNat 3#i32 = 3 from rfl,
      show I32.toNat 4#i32 = 4 from rfl, show I32.toNat 5#i32 = 5 from rfl,
      show I32.toNat 6#i32 = 6 from rfl, show I32.toNat 7#i32 = 7 from rfl,
      show I32.toNat 24#i32 = 24 from rfl, show I32.toNat 25#i32 = 25 from rfl,
      show I32.toNat 26#i32 = 26 from rfl, one_mul] at *
    have r0 : byte s1.val 0 = byte s.val 0 := by
      rw [s1_post1, byte_slice _ _ _ _ (by norm_num : 0 + 0 < 4) (le_of_le_of_eq (by norm_num : 4 ≤ 32) hts.symm)]; rfl
    have r1 : byte s1.val 1 = byte s.val 1 := by
      rw [s1_post1, byte_slice _ _ _ _ (by norm_num : 0 + 1 < 4) (le_of_le_of_eq (by norm_num : 4 ≤ 32) hts.symm)]; rfl
    have r2 : byte s1.val 2 = byte s.val 2 := by
      rw [s1_post1, byte_slice _ _ _ _ (by norm_num : 0 + 2 < 4) (le_of_le_of_eq (by norm_num : 4 ≤ 32) hts.symm)]; rfl
    have r3 : byte s1.val 3 = byte s.val 3 := by
      rw [s1_post1, byte_slice _ _ _ _ (by norm_num : 0 + 3 < 4) (le_of_le_of_eq (by norm_num : 4 ≤ 32) hts.symm)]; rfl
    have r4 : byte s2.val 0 = byte s.val 4 := by
      rw [s2_post1, byte_slice _ _ _ _ (by norm_num : 4 + 0 < 7) (le_of_le_of_eq (by norm_num : 7 ≤ 32) hts.symm)]; rfl
    have r5 : byte s2.val 1 = byte s.val 5 := by
      rw [s2_post1, byte_slice _ _ _ _ (by norm_num : 4 + 1 < 7) (le_of_le_of_eq (by norm_num : 7 ≤ 32) hts.symm)]; rfl
    have r6 : byte s2.val 2 = byte s.val 6 := by
      rw [s2_post1, byte_slice _ _ _ _ (by norm_num : 4 + 2 < 7) (le_of_le_of_eq (by norm_num : 7 ≤ 32) hts.symm)]; rfl
    have r7 : byte s3.val 0 = byte s.val 7 := by
      rw [s3_post1, byte_slice _ _ _ _ (by norm_num : 7 + 0 < 10) (le_of_le_of_eq (by norm_num : 10 ≤ 32) hts.symm)]; rfl
    have r8 : byte s3.val 1 = byte s.val 8 := by
      rw [s3_post1, byte_slice _ _ _ _ (by norm_num : 7 + 1 < 10) (le_of_le_of_eq (by norm_num : 10 ≤ 32) hts.symm)]; rfl
    have r9 : byte s3.val 2 = byte s.val 9 := by
      rw [s3_post1, byte_slice _ _ _ _ (by norm_num : 7 + 2 < 10) (le_of_le_of_eq (by norm_num : 10 ≤ 32) hts.symm)]; rfl
    have r10 : byte s4.val 0 = byte s.val 10 := by
      rw [s4_post1, byte_slice _ _ _ _ (by norm_num : 10 + 0 < 13) (le_of_le_of_eq (by norm_num : 13 ≤ 32) hts.symm)]; rfl
    have r11 : byte s4.val 1 = byte s.val 11 := by
      rw [s4_post1, byte_slice _ _ _ _ (by norm_num : 10 + 1 < 13) (le_of_le_of_eq (by norm_num : 13 ≤ 32) hts.symm)]; rfl
    have r12 : byte s4.val 2 = byte s.val 12 := by
      rw [s4_post1, byte_slice _ _ _ _ (by norm_num : 10 + 2 < 13) (le_of_le_of_eq (by norm_num : 13 ≤ 32) hts.symm)]; rfl
    have r13 : byte s5.val 0 = byte s.val 13 := by
      rw [s5_post1, byte_slice _ _ _ _ (by norm_num : 13 + 0 < 16) (le_of_le_of_eq (by norm_num : 16 ≤ 32) hts.symm)]; rfl
    have r14 : byte s5.val 1 = byte s.val 14 := by
      rw [s5_post1, byte_slice _ _ _ _ (by norm_num : 13 + 1 < 16) (le_of_le_of_eq (by norm_num : 16 ≤ 32) hts.symm)]; rfl
    have r15 : byte s5.val 2 = byte s.val 15 := by
      rw [s5_post1, byte_slice _ _ _ _ (by norm_num : 13 + 2 < 16) (le_of_le_of_eq (by norm_num : 16 ≤ 32) hts.symm)]; rfl
    have r16 : byte s6.val 0 = byte s.val 16 := by
      rw [s6_post1, byte_slice _ _ _ _ (by norm_num : 16 + 0 < 20) (le_of_le_of_eq (by norm_num : 20 ≤ 32) hts.symm)]; rfl
    have r17 : byte s6.val 1 = byte s.val 17 := by
      rw [s6_post1, byte_slice _ _ _ _ (by norm_num : 16 + 1 < 20) (le_of_le_of_eq (by norm_num : 20 ≤ 32) hts.symm)]; rfl
    have r18 : byte s6.val 2 = byte s.val 18 := by
      rw [s6_post1, byte_slice _ _ _ _ (by norm_num : 16 + 2 < 20) (le_of_le_of_eq (by norm_num : 20 ≤ 32) hts.symm)]; rfl
    have r19 : byte s6.val 3 = byte s.val 19 := by
      rw [s6_post1, byte_slice _ _ _ _ (by norm_num : 16 + 3 < 20) (le_of_le_of_eq (by norm_num : 20 ≤ 32) hts.symm)]; rfl
    have r20 : byte s7.val 0 = byte s.val 20 := by
      rw [s7_post1, byte_slice _ _ _ _ (by norm_num : 20 + 0 < 23) (le_of_le_of_eq (by norm_num : 23 ≤ 32) hts.symm)]; rfl
    have r21 : byte s7.val 1 = byte s.val 21 := by
      rw [s7_post1, byte_slice _ _ _ _ (by norm_num : 20 + 1 < 23) (le_of_le_of_eq (by norm_num : 23 ≤ 32) hts.symm)]; rfl
    have r22 : byte s7.val 2 = byte s.val 22 := by
      rw [s7_post1, byte_slice _ _ _ _ (by norm_num : 20 + 2 < 23) (le_of_le_of_eq (by norm_num : 23 ≤ 32) hts.symm)]; rfl
    have r23 : byte s8.val 0 = byte s.val 23 := by
      rw [s8_post1, byte_slice _ _ _ _ (by norm_num : 23 + 0 < 26) (le_of_le_of_eq (by norm_num : 26 ≤ 32) hts.symm)]; rfl
    have r24 : byte s8.val 1 = byte s.val 24 := by
      rw [s8_post1, byte_slice _ _ _ _ (by norm_num : 23 + 1 < 26) (le_of_le_of_eq (by norm_num : 26 ≤ 32) hts.symm)]; rfl
    have r25 : byte s8.val 2 = byte s.val 25 := by
      rw [s8_post1, byte_slice _ _ _ _ (by norm_num : 23 + 2 < 26) (le_of_le_of_eq (by norm_num : 26 ≤ 32) hts.symm)]; rfl
    have r26 : byte s9.val 0 = byte s.val 26 := by
      rw [s9_post1, byte_slice _ _ _ _ (by norm_num : 26 + 0 < 29) (le_of_le_of_eq (by norm_num : 29 ≤ 32) hts.symm)]; rfl
    have r27 : byte s9.val 1 = byte s.val 27 := by
      rw [s9_post1, byte_slice _ _ _ _ (by norm_num : 26 + 1 < 29) (le_of_le_of_eq (by norm_num : 29 ≤ 32) hts.symm)]; rfl
    have r28 : byte s9.val 2 = byte s.val 28 := by
      rw [s9_post1, byte_slice _ _ _ _ (by norm_num : 26 + 2 < 29) (le_of_le_of_eq (by norm_num : 29 ≤ 32) hts.symm)]; rfl
    have r29 : byte s10.val 0 = byte s.val 29 := by
      rw [s10_post1, byte_slice _ _ _ _ (by norm_num : 29 + 0 < 32) (le_of_le_of_eq (by norm_num : 32 ≤ 32) hts.symm)]; rfl
    have r30 : byte s10.val 1 = byte s.val 30 := by
      rw [s10_post1, byte_slice _ _ _ _ (by norm_num : 29 + 1 < 32) (le_of_le_of_eq (by norm_num : 32 ≤ 32) hts.symm)]; rfl
    have r31 : byte s10.val 2 = byte s.val 31 := by
      rw [s10_post1, byte_slice _ _ _ _ (by norm_num : 29 + 2 < 32) (le_of_le_of_eq (by norm_num : 32 ≤ 32) hts.symm)]; rfl
    simp only [r0, r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, r13, r14, r15, r16, r17, r18, r19, r20, r21, r22, r23, r24, r25, r26, r27, r28, r29, r30, r31] at *
    have w0 := byte_bound s.val 0
    have w1 := byte_bound s.val 1
    have w2 := byte_bound s.val 2
    have w3 := byte_bound s.val 3
    have w4 := byte_bound s.val 4
    have w5 := byte_bound s.val 5
    have w6 := byte_bound s.val 6
    have w7 := byte_bound s.val 7
    have w8 := byte_bound s.val 8
    have w9 := byte_bound s.val 9
    have w10 := byte_bound s.val 10
    have w11 := byte_bound s.val 11
    have w12 := byte_bound s.val 12
    have w13 := byte_bound s.val 13
    have w14 := byte_bound s.val 14
    have w15 := byte_bound s.val 15
    have w16 := byte_bound s.val 16
    have w17 := byte_bound s.val 17
    have w18 := byte_bound s.val 18
    have w19 := byte_bound s.val 19
    have w20 := byte_bound s.val 20
    have w21 := byte_bound s.val 21
    have w22 := byte_bound s.val 22
    have w23 := byte_bound s.val 23
    have w24 := byte_bound s.val 24
    have w25 := byte_bound s.val 25
    have w26 := byte_bound s.val 26
    have w27 := byte_bound s.val 27
    have w28 := byte_bound s.val 28
    obtain ⟨hC, hr⟩ := frombytes_chain (byte s.val 0) (byte s.val 1) (byte s.val 2) (byte s.val 3) (byte s.val 4) (byte s.val 5) (byte s.val 6) (byte s.val 7) (byte s.val 8) (byte s.val 9) (byte s.val 10) (byte s.val 11) (byte s.val 12) (byte s.val 13) (byte s.val 14) (byte s.val 15) (byte s.val 16) (byte s.val 17) (byte s.val 18) (byte s.val 19) (byte s.val 20) (byte s.val 21) (byte s.val 22) (byte s.val 23) (byte s.val 24) (byte s.val 25) (byte s.val 26) (byte s.val 27) (byte s.val 28) (byte s.val 29) (byte s.val 30) (byte s.val 31) h0.val i.val i1.val i2.val i3.val h5.val i4.val i5.val i6.val i7.val i8.val i10.val i11.val h01.val h91.val i13.val h21.val h11.val i15.val h41.val h31.val i17.val h61.val h51.val i19.val h81.val h71.val i22.val h12.val h02.val i24.val h32.val h22.val i26.val h52.val h42.val i28.val h72.val h62.val i30.val h92.val h82.val h1.val h2.val h3.val h4.val h6.val h7.val h8.val h9.val i9.val carry.val i12.val carry1.val i14.val carry2.val i16.val carry3.val i18.val carry4.val i20.val i21.val carry5.val i23.val carry6.val i25.val carry7.val i27.val carry8.val i29.val carry9.val i31.val w0 w1 w2 w3 w4 w5 w6 w7 w8 w9 w10 w11 w12 w13 w14 w15 w16 w17 w18 w19 w20 w21 w22 w23 w24 w25 w26 w27 w28 (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption) (by assumption)
    first
    | (clear * - hr; omega)
    | (refine ⟨?_, ?_⟩
       · rw [hle]
         generalize hT : (byte s.val 0 * 2 ^ 0 + byte s.val 1 * 2 ^ 8 + byte s.val 2 * 2 ^ 16 + byte s.val 3 * 2 ^ 24 + byte s.val 4 * 2 ^ 32 + byte s.val 5 * 2 ^ 40 + byte s.val 6 * 2 ^ 48 + byte s.val 7 * 2 ^ 56 + byte s.val 8 * 2 ^ 64 + byte s.val 9 * 2 ^ 72 + byte s.val 10 * 2 ^ 80 + byte s.val 11 * 2 ^ 88 + byte s.val 12 * 2 ^ 96 + byte s.val 13 * 2 ^ 104 + byte s.val 14 * 2 ^ 112 + byte s.val 15 * 2 ^ 120 + byte s.val 16 * 2 ^ 128 + byte s.val 17 * 2 ^ 136 + byte s.val 18 * 2 ^ 144 + byte s.val 19 * 2 ^ 152 + byte s.val 20 * 2 ^ 160 + byte s.val 21 * 2 ^ 168 + byte s.val 22 * 2 ^ 176 + byte s.val 23 * 2 ^ 184 + byte s.val 24 * 2 ^ 192 + byte s.val 25 * 2 ^ 200 + byte s.val 26 * 2 ^ 208 + byte s.val 27 * 2 ^ 216 + byte s.val 28 * 2 ^ 224 + byte s.val 29 * 2 ^ 232 + byte s.val 30 * 2 ^ 240 + byte s.val 31 * 2 ^ 248) % 2 ^ 255 = T
         have hC' : h02.val * 2 ^ 0 + h12.val * 2 ^ 26 + h22.val * 2 ^ 51 + h32.val * 2 ^ 77 + h42.val * 2 ^ 102 + h52.val * 2 ^ 128 + h62.val * 2 ^ 153 + h72.val * 2 ^ 179 + h82.val * 2 ^ 204 + h92.val * 2 ^ 230 = T - carry.val * (2 ^ 255 - 19) := by rw [← hT]; exact hC
         unfold P
         simp only [feV, Array.make]
         simp [getElem!_pos, i32_post, i33_post, i34_post, i35_post, i36_post, i37_post, i38_post, i39_post, i40_post, i41_post]
         clear * - hC'
         omega
       · clear * - hr i32_post i33_post i34_post i35_post i36_post i37_post i38_post i39_post i40_post i41_post
         intro j hj
         have hj' : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 := by omega
         rcases hj' with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
           simp [getElem!_pos, Array.make, i32_post, i33_post, i34_post, i35_post, i36_post, i37_post, i38_post, i39_post, i40_post, i41_post] <;> omega)

#print axioms fe_frombytes_spec

end NonosExtraction.FieldSerialize
