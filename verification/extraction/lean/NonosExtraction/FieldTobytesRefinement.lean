/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The canonical encoding of a field element (F-11, NKA-2026-171) on the
extracted code of src/crypto/asymmetric/ed25519/field/tobytes.rs.

`fe_tobytes_spec`: for limbs within 2^30 either side of zero, `fe_tobytes`
never fails and its 32 little-endian bytes are the value the limbs denote,
reduced mod p = 2^255 - 19. So the bytes are below p, and two elements
encode alike exactly when they are equal mod p, which is what `fe_equal`,
`fe_is_odd` and the point encoder rely on.

The proof follows the Rust in three steps, each closed by omega over the
integers: the carry chain that reads q from the limbs is the floor of the
value over p (`q_floor`), the second pass leaves the value less q times p in
limbs of 26 and 25 bits (`carry_exact`), and the byte packing reads those
limbs back (`pack_exact`). The signed shifts, the mask and the byte casts
are tied to integer arithmetic on the way (`i64_shr`, `i64_shl`,
`i64_and_mask`, `i64_or`, `i64_hcast`).
-/

import NonosExtraction.ModCryptoAsymmetricEd25519FieldTobytes.Funs

open Aeneas Aeneas.Std Result
open nonos_m_crypto_asymmetric_ed25519_field_tobytes

set_option linter.hashCommand false

namespace NonosExtraction.FieldTobytes


theorem i64_toInt (x : I64) : x.val = Int.bmod (x.bv.toNat : Int) (2 ^ 64) := by
  show x.bv.toInt = _
  rw [BitVec.toInt_eq_toNat_bmod]

@[step] theorem i64_shl (x : I64) (k : I32) (h0 : 0 ≤ k.val) (h1 : k.val < 64)
    (lo : -2 ^ 63 ≤ x.val * 2 ^ k.toNat) (hi : x.val * 2 ^ k.toNat < 2 ^ 63) :
    x <<< k ⦃ r => r.val = x.val * 2 ^ k.toNat ⦄ := by
  simp only [HShiftLeft.hShiftLeft, IScalar.shiftLeft_IScalar, IScalar.shiftLeft, ge_iff_le, h0, if_true]
  have : k.toNat < IScalarTy.I64.numBits := by simp; omega
  simp only [this, if_true, WP.spec_ok]
  show (x.bv.shiftLeft k.toNat).toInt = x.val * 2 ^ k.toNat
  have e := i64_toInt x
  rw [show x.bv.shiftLeft k.toNat = x.bv <<< k.toNat from rfl, BitVec.toInt_shiftLeft, Nat.shiftLeft_eq]
  generalize k.toNat = n at *
  push_cast
  rw [e] at lo hi ⊢
  generalize (x.bv.toNat : Int) = t at *
  simp only [show (2 : Nat) ^ 64 = 18446744073709551616 from rfl] at *
  have hm : t.bmod 18446744073709551616 ≡ t [ZMOD ((18446744073709551616 : Nat) : Int)] :=
    Int.bmod_emod
  obtain ⟨j, hj⟩ := hm.dvd
  have ht : t = t.bmod 18446744073709551616 + 18446744073709551616 * j := by push_cast at hj; omega
  generalize t.bmod 18446744073709551616 = s at *
  subst ht
  have hx : ((s + 18446744073709551616 * j) * 2 ^ n) % ((18446744073709551616 : Nat) : Int) =
      (s * 2 ^ n) % 18446744073709551616 := by
    rw [show (s + 18446744073709551616 * j) * 2 ^ n = s * 2 ^ n + 18446744073709551616 * (j * 2 ^ n) by ring]
    push_cast; exact Int.add_mul_emod_self_left _ _ _
  rw [Int.bmod_def, hx]
  generalize s * 2 ^ n = u at *
  push_cast
  split <;> omega

theorem i64_emod (x : I64) (k : Nat) (hk : k ≤ 64) :
    x.val % 2 ^ k = ((x.bv.toNat % 2 ^ k : Nat) : Int) := by
  rw [i64_toInt]
  have hd : (2 : Int) ^ k ∣ (2 : Int) ^ 64 := pow_dvd_pow 2 hk
  have hb : Int.bmod (x.bv.toNat : Int) (2 ^ 64) % (2 : Int) ^ 64 = (x.bv.toNat : Int) % 2 ^ 64 := by
    have := @Int.bmod_emod (x.bv.toNat : Int) (2 ^ 64); push_cast at this; exact this
  rw [Int.natCast_mod, Nat.cast_pow, Nat.cast_ofNat, ← Int.emod_emod_of_dvd _ hd, hb,
    Int.emod_emod_of_dvd _ hd]

theorem i64_small (x : I64) (h : x.bv.toNat < 2 ^ 63) : x.val = x.bv.toNat := by
  rw [i64_toInt]; exact Int.bmod_eq_of_le (by omega) (by push_cast; omega)

theorem i64_nonneg (x : I64) (h0 : 0 ≤ x.val) : x.val = x.bv.toNat ∧ x.bv.toNat < 2 ^ 63 := by
  have e := i64_toInt x
  have hb : x.bv.toNat < 2 ^ 64 := x.bv.isLt
  rw [Int.bmod_def] at e
  push_cast at e
  split at e <;> omega

@[step] theorem i64_and_mask (x m : I64) (hm : m.val = 2 ^ 25 - 1) :
    lift (x &&& m) ⦃ r => r.val = x.val % 2 ^ 25 ∧ 0 ≤ r.val ⦄ := by
  simp only [lift, WP.spec_ok]
  have hm' := (i64_nonneg m (by omega)).1
  have hmn : m.bv.toNat = 2 ^ 25 - 1 := by omega
  have hr : (x &&& m).bv.toNat = x.bv.toNat % 2 ^ 25 := by
    show (x.bv &&& m.bv).toNat = _
    rw [BitVec.toNat_and, hmn, Nat.and_two_pow_sub_one_eq_mod]
  have hs := i64_small (x &&& m) (by rw [hr]; omega)
  rw [hs, hr, i64_emod x 25 (by omega)]
  omega

theorem i64_or (a b : I64) (n : Nat) (hn : n ≤ 8) (ha : 0 ≤ a.val ∧ a.val < 2 ^ n)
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
  have h8 : 2 ^ n ≤ 2 ^ 8 := Nat.pow_le_pow_right (by omega) hn
  have hs := i64_small (a ||| b) (by rw [hor]; omega)
  rw [hs, hor]; push_cast; omega

@[step] theorem i64_hcast (x : I64) :
    lift (IScalar.hcast .U8 x) ⦃ r => (r.val : Int) = x.val % 256 ⦄ := by
  simp only [lift, WP.spec_ok]
  rw [show (256 : Int) = 2 ^ 8 by norm_num, i64_emod x 8 (by omega)]
  show (((x.bv.signExtend 8).toNat : Nat) : Int) = _
  rw [BitVec.signExtend_eq_setWidth_of_le _ (by decide), BitVec.toNat_setWidth]

@[step] theorem i64_shr (x : I64) (k : I32) (h0 : 0 ≤ k.val) (h1 : k.val < 64) :
    x >>> k ⦃ r => r.val = x.val / 2 ^ k.toNat ⦄ := by
  simp only [HShiftRight.hShiftRight, IScalar.shiftRight_IScalar, IScalar.shiftRight, ge_iff_le, h0, if_true]
  have : k.toNat < IScalarTy.I64.numBits := by simp; omega
  simp only [this, if_true, WP.spec_ok]
  show (x.bv.sshiftRight k.toNat).toInt = x.bv.toInt / 2 ^ k.toNat
  rw [BitVec.toInt_sshiftRight, Int.shiftRight_eq_div_pow]; push_cast; rfl

@[step] theorem i32_to_i64 (x : I32) : lift (IScalar.cast .I64 x) ⦃ r => r.val = x.val ⦄ := by
  simp only [lift, WP.spec_ok]
  exact IScalar.val_mod_pow_greater_numBits _ _ (by decide)

abbrev Fe := crypto.asymmetric.ed25519.field.types.Fe

def leval : List Std.U8 → Int
  | [] => 0
  | b :: bs => b.val + 256 * leval bs

def P : Int := 2 ^ 255 - 19

/-- The integer the ten limbs denote, before reduction mod p. -/
def feV (f : Fe) : Int :=
  (f.val[0]!).val + (f.val[1]!).val * 2 ^ 26 + (f.val[2]!).val * 2 ^ 51 +
    (f.val[3]!).val * 2 ^ 77 + (f.val[4]!).val * 2 ^ 102 + (f.val[5]!).val * 2 ^ 128 +
    (f.val[6]!).val * 2 ^ 153 + (f.val[7]!).val * 2 ^ 179 + (f.val[8]!).val * 2 ^ 204 +
    (f.val[9]!).val * 2 ^ 230

/-- Each limb within 2^30 of zero. -/
def Limbs (f : Fe) : Prop := ∀ i < 10, -2 ^ 30 ≤ (f.val[i]!).val ∧ (f.val[i]!).val ≤ 2 ^ 30


theorem or_val (a b : I64) (n : Nat) (hn : n ≤ 8) (ha : 0 ≤ a.val ∧ a.val < 2 ^ n)
    (hb : 0 ≤ b.val ∧ b.val < 2 ^ 62) (hd : b.val % 2 ^ n = 0) : (a ||| b).val = a.val + b.val := by
  have := i64_or a b n hn ha hb hd
  simpa [lift, WP.spec_ok] using this

theorem q_floor (h0 h1 h2 h3 h4 h5 h6 h7 h8 h9 q0 q1 q2 q3 q4 q5 q6 q7 q8 q9 q10 : Int)
    (b0 : -2^30 ≤ h0 ∧ h0 ≤ 2^30)
    (b1 : -2^30 ≤ h1 ∧ h1 ≤ 2^30)
    (b2 : -2^30 ≤ h2 ∧ h2 ≤ 2^30)
    (b3 : -2^30 ≤ h3 ∧ h3 ≤ 2^30)
    (b4 : -2^30 ≤ h4 ∧ h4 ≤ 2^30)
    (b5 : -2^30 ≤ h5 ∧ h5 ≤ 2^30)
    (b6 : -2^30 ≤ h6 ∧ h6 ≤ 2^30)
    (b7 : -2^30 ≤ h7 ∧ h7 ≤ 2^30)
    (b8 : -2^30 ≤ h8 ∧ h8 ≤ 2^30)
    (b9 : -2^30 ≤ h9 ∧ h9 ≤ 2^30)
    (e0 : q0 = (19*h9 + 2^24)/2^25)
    (e1 : q1 = (h0 + q0)/2^26)
    (e2 : q2 = (h1 + q1)/2^25)
    (e3 : q3 = (h2 + q2)/2^26)
    (e4 : q4 = (h3 + q3)/2^25)
    (e5 : q5 = (h4 + q4)/2^26)
    (e6 : q6 = (h5 + q5)/2^25)
    (e7 : q7 = (h6 + q6)/2^26)
    (e8 : q8 = (h7 + q7)/2^25)
    (e9 : q9 = (h8 + q8)/2^26)
    (e10 : q10 = (h9 + q9)/2^25) :
    q10 * (2^255-19) ≤ h0 + h1*2^26 + h2*2^51 + h3*2^77 + h4*2^102 + h5*2^128 + h6*2^153 + h7*2^179 + h8*2^204 + h9*2^230 ∧ h0 + h1*2^26 + h2*2^51 + h3*2^77 + h4*2^102 + h5*2^128 + h6*2^153 + h7*2^179 + h8*2^204 + h9*2^230 < (q10+1) * (2^255-19) := by
  subst e0 e1 e2 e3 e4 e5 e6 e7 e8 e9 e10
  omega

theorem carry_exact (h0 h1 h2 h3 h4 h5 h6 h7 h8 h9 q a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 d1 d2 d3 d4 d5 d6 d7 d8 d9 g0 g1 g2 g3 g4 g5 g6 g7 g8 g9 : Int)
    (hq : q * (2^255-19) ≤ h0 + h1*2^26 + h2*2^51 + h3*2^77 + h4*2^102 + h5*2^128 + h6*2^153 + h7*2^179 + h8*2^204 + h9*2^230 ∧ h0 + h1*2^26 + h2*2^51 + h3*2^77 + h4*2^102 + h5*2^128 + h6*2^153 + h7*2^179 + h8*2^204 + h9*2^230 < (q+1) * (2^255-19))
    (ea0 : a0 = h0 + q*19)
    (ed1 : d1 = a0/2^26)
    (ea1 : a1 = h1 + d1)
    (eg0 : g0 = a0 - d1*2^26)
    (ed2 : d2 = a1/2^25)
    (ea2 : a2 = h2 + d2)
    (eg1 : g1 = a1 - d2*2^25)
    (ed3 : d3 = a2/2^26)
    (ea3 : a3 = h3 + d3)
    (eg2 : g2 = a2 - d3*2^26)
    (ed4 : d4 = a3/2^25)
    (ea4 : a4 = h4 + d4)
    (eg3 : g3 = a3 - d4*2^25)
    (ed5 : d5 = a4/2^26)
    (ea5 : a5 = h5 + d5)
    (eg4 : g4 = a4 - d5*2^26)
    (ed6 : d6 = a5/2^25)
    (ea6 : a6 = h6 + d6)
    (eg5 : g5 = a5 - d6*2^25)
    (ed7 : d7 = a6/2^26)
    (ea7 : a7 = h7 + d7)
    (eg6 : g6 = a6 - d7*2^26)
    (ed8 : d8 = a7/2^25)
    (ea8 : a8 = h8 + d8)
    (eg7 : g7 = a7 - d8*2^25)
    (ed9 : d9 = a8/2^26)
    (ea9 : a9 = h9 + d9)
    (eg8 : g8 = a8 - d9*2^26)
    (eg9 : g9 = a9 % 2^25) :
    g0 + g1*2^26 + g2*2^51 + g3*2^77 + g4*2^102 + g5*2^128 + g6*2^153 + g7*2^179 + g8*2^204 + g9*2^230 = h0 + h1*2^26 + h2*2^51 + h3*2^77 + h4*2^102 + h5*2^128 + h6*2^153 + h7*2^179 + h8*2^204 + h9*2^230 - q*(2^255-19) ∧ (0 ≤ g0 ∧ g0 < 2^26 ∧ 0 ≤ g1 ∧ g1 < 2^25 ∧ 0 ≤ g2 ∧ g2 < 2^26 ∧ 0 ≤ g3 ∧ g3 < 2^25 ∧ 0 ≤ g4 ∧ g4 < 2^26 ∧ 0 ≤ g5 ∧ g5 < 2^25 ∧ 0 ≤ g6 ∧ g6 < 2^26 ∧ 0 ≤ g7 ∧ g7 < 2^25 ∧ 0 ≤ g8 ∧ g8 < 2^26 ∧ 0 ≤ g9 ∧ g9 < 2^25) := by
  subst ea0 ed1 ea1 ed2 ea2 ed3 ea3 ed4 ea4 ed5 ea5 ed6 ea6 ed7 ea7 ed8 ea8 ed9 ea9 eg0 eg1 eg2 eg3 eg4 eg5 eg6 eg7 eg8 eg9
  omega

theorem pack_exact (g0 g1 g2 g3 g4 g5 g6 g7 g8 g9 s0 s1 s2 s3 s4 s5 s6 s7 s8 s9 s10 s11 s12 s13 s14 s15 s16 s17 s18 s19 s20 s21 s22 s23 s24 s25 s26 s27 s28 s29 s30 s31 : Int)
    (r0 : 0 ≤ g0 ∧ g0 < 2^26)
    (r1 : 0 ≤ g1 ∧ g1 < 2^25)
    (r2 : 0 ≤ g2 ∧ g2 < 2^26)
    (r3 : 0 ≤ g3 ∧ g3 < 2^25)
    (r4 : 0 ≤ g4 ∧ g4 < 2^26)
    (r5 : 0 ≤ g5 ∧ g5 < 2^25)
    (r6 : 0 ≤ g6 ∧ g6 < 2^26)
    (r7 : 0 ≤ g7 ∧ g7 < 2^25)
    (r8 : 0 ≤ g8 ∧ g8 < 2^26)
    (r9 : 0 ≤ g9 ∧ g9 < 2^25)
    (es0 : s0 = (g0) % 256)
    (es1 : s1 = ((g0/2^8)) % 256)
    (es2 : s2 = ((g0/2^16)) % 256)
    (es3 : s3 = (((g0/2^24) + (g1*2^2))) % 256)
    (es4 : s4 = ((g1/2^6)) % 256)
    (es5 : s5 = ((g1/2^14)) % 256)
    (es6 : s6 = (((g1/2^22) + (g2*2^3))) % 256)
    (es7 : s7 = ((g2/2^5)) % 256)
    (es8 : s8 = ((g2/2^13)) % 256)
    (es9 : s9 = (((g2/2^21) + (g3*2^5))) % 256)
    (es10 : s10 = ((g3/2^3)) % 256)
    (es11 : s11 = ((g3/2^11)) % 256)
    (es12 : s12 = (((g3/2^19) + (g4*2^6))) % 256)
    (es13 : s13 = ((g4/2^2)) % 256)
    (es14 : s14 = ((g4/2^10)) % 256)
    (es15 : s15 = ((g4/2^18)) % 256)
    (es16 : s16 = (g5) % 256)
    (es17 : s17 = ((g5/2^8)) % 256)
    (es18 : s18 = ((g5/2^16)) % 256)
    (es19 : s19 = (((g5/2^24) + (g6*2^1))) % 256)
    (es20 : s20 = ((g6/2^7)) % 256)
    (es21 : s21 = ((g6/2^15)) % 256)
    (es22 : s22 = (((g6/2^23) + (g7*2^3))) % 256)
    (es23 : s23 = ((g7/2^5)) % 256)
    (es24 : s24 = ((g7/2^13)) % 256)
    (es25 : s25 = (((g7/2^21) + (g8*2^4))) % 256)
    (es26 : s26 = ((g8/2^4)) % 256)
    (es27 : s27 = ((g8/2^12)) % 256)
    (es28 : s28 = (((g8/2^20) + (g9*2^6))) % 256)
    (es29 : s29 = ((g9/2^2)) % 256)
    (es30 : s30 = ((g9/2^10)) % 256)
    (es31 : s31 = ((g9/2^18)) % 256) :
    s0 + s1*2^8 + s2*2^16 + s3*2^24 + s4*2^32 + s5*2^40 + s6*2^48 + s7*2^56 + s8*2^64 + s9*2^72 + s10*2^80 + s11*2^88 + s12*2^96 + s13*2^104 + s14*2^112 + s15*2^120 + s16*2^128 + s17*2^136 + s18*2^144 + s19*2^152 + s20*2^160 + s21*2^168 + s22*2^176 + s23*2^184 + s24*2^192 + s25*2^200 + s26*2^208 + s27*2^216 + s28*2^224 + s29*2^232 + s30*2^240 + s31*2^248 = g0 + g1*2^26 + g2*2^51 + g3*2^77 + g4*2^102 + g5*2^128 + g6*2^153 + g7*2^179 + g8*2^204 + g9*2^230 := by
  subst es0 es1 es2 es3 es4 es5 es6 es7 es8 es9 es10 es11 es12 es13 es14 es15 es16 es17 es18 es19 es20 es21 es22 es23 es24 es25 es26 es27 es28 es29 es30 es31
  omega

set_option maxHeartbeats 4000000 in
set_option maxRecDepth 100000 in
theorem fe_tobytes_spec (f : Fe) (hb : Limbs f) :
    crypto.asymmetric.ed25519.field.tobytes.fe_tobytes f ⦃ s => leval s.val = feV f % P ⦄ := by
  have b0 : -2 ^ 30 ≤ (f.val[0]'(by simp)).val ∧ (f.val[0]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 0 (by omega); simpa [getElem!_pos, show 0 < f.val.length by simp] using this
  have b1 : -2 ^ 30 ≤ (f.val[1]'(by simp)).val ∧ (f.val[1]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 1 (by omega); simpa [getElem!_pos, show 1 < f.val.length by simp] using this
  have b2 : -2 ^ 30 ≤ (f.val[2]'(by simp)).val ∧ (f.val[2]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 2 (by omega); simpa [getElem!_pos, show 2 < f.val.length by simp] using this
  have b3 : -2 ^ 30 ≤ (f.val[3]'(by simp)).val ∧ (f.val[3]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 3 (by omega); simpa [getElem!_pos, show 3 < f.val.length by simp] using this
  have b4 : -2 ^ 30 ≤ (f.val[4]'(by simp)).val ∧ (f.val[4]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 4 (by omega); simpa [getElem!_pos, show 4 < f.val.length by simp] using this
  have b5 : -2 ^ 30 ≤ (f.val[5]'(by simp)).val ∧ (f.val[5]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 5 (by omega); simpa [getElem!_pos, show 5 < f.val.length by simp] using this
  have b6 : -2 ^ 30 ≤ (f.val[6]'(by simp)).val ∧ (f.val[6]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 6 (by omega); simpa [getElem!_pos, show 6 < f.val.length by simp] using this
  have b7 : -2 ^ 30 ≤ (f.val[7]'(by simp)).val ∧ (f.val[7]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 7 (by omega); simpa [getElem!_pos, show 7 < f.val.length by simp] using this
  have b8 : -2 ^ 30 ≤ (f.val[8]'(by simp)).val ∧ (f.val[8]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 8 (by omega); simpa [getElem!_pos, show 8 < f.val.length by simp] using this
  have b9 : -2 ^ 30 ≤ (f.val[9]'(by simp)).val ∧ (f.val[9]'(by simp)).val ≤ 2 ^ 30 := by
    have := hb 9 (by omega); simpa [getElem!_pos, show 9 < f.val.length by simp] using this
  unfold crypto.asymmetric.ed25519.field.tobytes.fe_tobytes
  step*
  have t1 : I32.toNat 1#i32 = 1 := rfl
  have t2 : I32.toNat 2#i32 = 2 := rfl
  have t3 : I32.toNat 3#i32 = 3 := rfl
  have t4 : I32.toNat 4#i32 = 4 := rfl
  have t5 : I32.toNat 5#i32 = 5 := rfl
  have t6 : I32.toNat 6#i32 = 6 := rfl
  have t7 : I32.toNat 7#i32 = 7 := rfl
  have t8 : I32.toNat 8#i32 = 8 := rfl
  have t10 : I32.toNat 10#i32 = 10 := rfl
  have t11 : I32.toNat 11#i32 = 11 := rfl
  have t12 : I32.toNat 12#i32 = 12 := rfl
  have t13 : I32.toNat 13#i32 = 13 := rfl
  have t14 : I32.toNat 14#i32 = 14 := rfl
  have t15 : I32.toNat 15#i32 = 15 := rfl
  have t16 : I32.toNat 16#i32 = 16 := rfl
  have t18 : I32.toNat 18#i32 = 18 := rfl
  have t19 : I32.toNat 19#i32 = 19 := rfl
  have t20 : I32.toNat 20#i32 = 20 := rfl
  have t21 : I32.toNat 21#i32 = 21 := rfl
  have t22 : I32.toNat 22#i32 = 22 := rfl
  have t23 : I32.toNat 23#i32 = 23 := rfl
  have t24 : I32.toNat 24#i32 = 24 := rfl
  have t25 : I32.toNat 25#i32 = 25 := rfl
  have t26 : I32.toNat 26#i32 = 26 := rfl
  simp only [t1, t2, t3, t4, t5, t6, t7, t8, t10, t11, t12, t13, t14, t15, t16, t18, t19, t20, t21, t22, t23, t24, t25, t26, one_mul] at *
  have w0 : -2 ^ 30 ≤ h0.val ∧ h0.val ≤ 2 ^ 30 := by rw [h0_post, i_post]; exact b0
  have v0 : (f.val[0]!).val = h0.val := by rw [h0_post, i_post]; simp [getElem!_pos]
  have u0 : (f.val[0]'(by simp)).val = h0.val := by rw [h0_post, i_post]
  have w1 : -2 ^ 30 ≤ h1.val ∧ h1.val ≤ 2 ^ 30 := by rw [h1_post, i1_post]; exact b1
  have v1 : (f.val[1]!).val = h1.val := by rw [h1_post, i1_post]; simp [getElem!_pos]
  have u1 : (f.val[1]'(by simp)).val = h1.val := by rw [h1_post, i1_post]
  have w2 : -2 ^ 30 ≤ h2.val ∧ h2.val ≤ 2 ^ 30 := by rw [h2_post, i2_post]; exact b2
  have v2 : (f.val[2]!).val = h2.val := by rw [h2_post, i2_post]; simp [getElem!_pos]
  have u2 : (f.val[2]'(by simp)).val = h2.val := by rw [h2_post, i2_post]
  have w3 : -2 ^ 30 ≤ h3.val ∧ h3.val ≤ 2 ^ 30 := by rw [h3_post, i3_post]; exact b3
  have v3 : (f.val[3]!).val = h3.val := by rw [h3_post, i3_post]; simp [getElem!_pos]
  have u3 : (f.val[3]'(by simp)).val = h3.val := by rw [h3_post, i3_post]
  have w4 : -2 ^ 30 ≤ h4.val ∧ h4.val ≤ 2 ^ 30 := by rw [h4_post, i4_post]; exact b4
  have v4 : (f.val[4]!).val = h4.val := by rw [h4_post, i4_post]; simp [getElem!_pos]
  have u4 : (f.val[4]'(by simp)).val = h4.val := by rw [h4_post, i4_post]
  have w5 : -2 ^ 30 ≤ h5.val ∧ h5.val ≤ 2 ^ 30 := by rw [h5_post, i5_post]; exact b5
  have v5 : (f.val[5]!).val = h5.val := by rw [h5_post, i5_post]; simp [getElem!_pos]
  have u5 : (f.val[5]'(by simp)).val = h5.val := by rw [h5_post, i5_post]
  have w6 : -2 ^ 30 ≤ h6.val ∧ h6.val ≤ 2 ^ 30 := by rw [h6_post, i6_post]; exact b6
  have v6 : (f.val[6]!).val = h6.val := by rw [h6_post, i6_post]; simp [getElem!_pos]
  have u6 : (f.val[6]'(by simp)).val = h6.val := by rw [h6_post, i6_post]
  have w7 : -2 ^ 30 ≤ h7.val ∧ h7.val ≤ 2 ^ 30 := by rw [h7_post, i7_post]; exact b7
  have v7 : (f.val[7]!).val = h7.val := by rw [h7_post, i7_post]; simp [getElem!_pos]
  have u7 : (f.val[7]'(by simp)).val = h7.val := by rw [h7_post, i7_post]
  have w8 : -2 ^ 30 ≤ h8.val ∧ h8.val ≤ 2 ^ 30 := by rw [h8_post, i8_post]; exact b8
  have v8 : (f.val[8]!).val = h8.val := by rw [h8_post, i8_post]; simp [getElem!_pos]
  have u8 : (f.val[8]'(by simp)).val = h8.val := by rw [h8_post, i8_post]
  have w9 : -2 ^ 30 ≤ h9.val ∧ h9.val ≤ 2 ^ 30 := by rw [h9_post, i9_post]; exact b9
  have v9 : (f.val[9]!).val = h9.val := by rw [h9_post, i9_post]; simp [getElem!_pos]
  have u9 : (f.val[9]'(by simp)).val = h9.val := by rw [h9_post, i9_post]
  have hQ := q_floor h0.val h1.val h2.val h3.val h4.val h5.val h6.val h7.val h8.val h9.val q.val q1.val q2.val q3.val q4.val q5.val q6.val q7.val q8.val q9.val q10.val w0 w1 w2 w3 w4 w5 w6 w7 w8 w9 (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
  have hC := carry_exact h0.val h1.val h2.val h3.val h4.val h5.val h6.val h7.val h8.val h9.val q10.val h01.val h11.val h21.val h31.val h41.val h51.val h61.val h71.val h81.val h91.val c.val c1.val c2.val c3.val c4.val c5.val c6.val c7.val c8.val h02.val h12.val h22.val h32.val h42.val h52.val h62.val h72.val h82.val h92.val hQ (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
  obtain ⟨hC, hr⟩ := hC
  have oi42 : i42.val = i40.val + i41.val := by rw [i42_post1]; exact or_val i40 i41 2 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi50 : i50.val = i48.val + i49.val := by rw [i50_post1]; exact or_val i48 i49 3 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi58 : i58.val = i56.val + i57.val := by rw [i58_post1]; exact or_val i56 i57 5 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi66 : i66.val = i64.val + i65.val := by rw [i66_post1]; exact or_val i64 i65 6 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi81 : i81.val = i79.val + i80.val := by rw [i81_post1]; exact or_val i79 i80 1 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi89 : i89.val = i87.val + i88.val := by rw [i89_post1]; exact or_val i87 i88 3 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi97 : i97.val = i95.val + i96.val := by rw [i97_post1]; exact or_val i95 i96 4 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have oi105 : i105.val = i103.val + i104.val := by rw [i105_post1]; exact or_val i103 i104 6 (by omega) ⟨by omega, by omega⟩ ⟨by omega, by omega⟩ (by omega)
  have hB := pack_exact h02.val h12.val h22.val h32.val h42.val h52.val h62.val h72.val h82.val h92.val (i35.val : Int) (i37.val : Int) (i39.val : Int) (i43.val : Int) (i45.val : Int) (i47.val : Int) (i51.val : Int) (i53.val : Int) (i55.val : Int) (i59.val : Int) (i61.val : Int) (i63.val : Int) (i67.val : Int) (i69.val : Int) (i71.val : Int) (i73.val : Int) (i74.val : Int) (i76.val : Int) (i78.val : Int) (i82.val : Int) (i84.val : Int) (i86.val : Int) (i90.val : Int) (i92.val : Int) (i94.val : Int) (i98.val : Int) (i100.val : Int) (i102.val : Int) (i106.val : Int) (i108.val : Int) (i110.val : Int) (i112.val : Int) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
  simp only [leval, feV, Array.make, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9]
  clear * - hB hC hQ
  unfold P
  omega
#print axioms fe_tobytes_spec

end NonosExtraction.FieldTobytes
