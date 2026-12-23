/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The Ed25519 verification rule of NKA-2026-169 (F-11), on the extracted
`verify_equation` of src/crypto/asymmetric/ed25519/equation.rs: for the
challenge k, it accepts exactly when S < L, the key and R are the canonical
encodings of curve points A and R of order not dividing 8, and [S]B = R + [k]A
in the curve group, with no cofactor. `Enc e Q` is the canonical encoding: the
low 255 bits of e are y below p and the top bit is the parity of x. The two
sides are compared by their encodings, which `enc_inj` shows determine a
curve point.
-/
import NonosExtraction.PointLadderValueRefinement
import NonosExtraction.PointEncodeRefinement
import NonosExtraction.ScGeRefinement
import NonosExtraction.ScalarLRefinement
import NonosExtraction.FieldEqualRefinement

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointVerify

open nonos_m_crypto_asymmetric_ed25519_point_scalarmult
open NonosExtraction.FieldTobytes (P feV leval)
open NonosExtraction.PointLadder (GeP3 Ok3)
open NonosExtraction.PointLadderValue (Rep kN B conv modP_iff unpack_same)
open NonosExtraction.PointDecodeComplete (F)
open NonosExtraction.EdwardsGroup (OnCurve Point)

local notation "dD" =>
  (feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D : F)

/-- The bytes `e` are the canonical encoding of the affine point `Q`: the low
    255 bits are y below p and the top bit is the parity of x. -/
def Enc (e : Array Std.U8 32#usize) (Q : F × F) : Prop :=
  leval e.val % 2 ^ 255 = (Q.2.val : Int) ∧ ((e.val[31]!).val : Int) / 128 = (Q.1.val : Int) % 2

theorem P_nat : P = ((2 ^ 255 - 19 : ℕ) : ℤ) := by unfold P; norm_num

theorem val_int (a : Int) : (((a : F).val : ℕ) : Int) = a % P := by
  rw [ZMod.val_intCast, P_nat]

theorem val_lt (a : F) : ((a.val : ℕ) : Int) < P := by
  rw [P_nat]; exact_mod_cast ZMod.val_lt a

theorem one_add_ne {Q : F × F} (h : OnCurve dD Q) : 1 + dD * Q.2 ^ 2 ≠ 0 := by
  intro h0
  have hy : Q.2 ^ 2 = 1 := by simp only [OnCurve] at h; linear_combination h + Q.1 ^ 2 * h0
  apply EdwardsGroup.D_not_square
  obtain ⟨w, hw⟩ : ∃ w : F, w ^ 2 = -1 := ⟨_, PointDecodeComplete.sqrtm1_sq⟩
  exact ⟨w, by rw [← sq, hw]; linear_combination h0 - dD * hy⟩

/-- A curve point is fixed by y and the parity of x. -/
theorem enc_inj {Q1 Q2 : F × F} (h1 : OnCurve dD Q1) (h2 : OnCurve dD Q2) (hy : Q1.2 = Q2.2)
    (hp : Q1.1.val % 2 = Q2.1.val % 2) : Q1 = Q2 := by
  obtain ⟨x1, y1⟩ := Q1
  obtain ⟨x2, y2⟩ := Q2
  simp only at hy hp
  subst hy
  have hk := one_add_ne h1
  simp only [OnCurve] at h1 h2 hk
  have hsq : (x1 - x2) * (x1 + x2) = 0 := mul_right_cancel₀ hk (by linear_combination h2 - h1)
  rcases mul_eq_zero.mp hsq with h | h
  · rw [sub_eq_zero.mp h]
  · have hx : x1 = -x2 := by linear_combination h
    by_cases h0 : x2 = 0
    · rw [hx, h0, neg_zero]
    · exfalso
      rw [hx, ZMod.neg_val, if_neg h0] at hp
      have := ZMod.val_lt x2
      have hodd : (2 ^ 255 - 19) % 2 = 1 := by norm_num
      omega

theorem enc_unique {e : Array Std.U8 32#usize} {Q1 Q2 : F × F} (h1 : OnCurve dD Q1) (h2 : OnCurve dD Q2)
    (e1 : Enc e Q1) (e2 : Enc e Q2) : Q1 = Q2 := by
  refine enc_inj h1 h2 ?_ ?_
  · have h := e1.1.symm.trans e2.1
    exact ZMod.val_injective _ (by exact_mod_cast h)
  · have h := e1.2.symm.trans e2.2
    omega

/-- The decoder crate point, back in the ladder crate. -/
def unconv (p : GeP3) : nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.GeP3 :=
  { x := p.x, y := p.y, z := p.z, t := p.t }

set_option maxRecDepth 100000 in
theorem pack_same (p : GeP3) :
    crypto.asymmetric.ed25519.point.pack.ge_pack p =
      nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.pack.ge_pack (unconv p) := rfl

theorem fermat {z : F} (hz : z ≠ 0) : z * z ^ (2 ^ 255 - 21) = 1 := by
  rw [← pow_succ']
  have := ZMod.pow_card_sub_one_eq_one hz
  norm_num at this ⊢; exact this

/-- `ge_pack` of a representative of `Q` is its canonical encoding. -/
theorem pack_enc (p : GeP3) (Q : F × F) (hp : Rep p Q) :
    crypto.asymmetric.ed25519.point.pack.ge_pack p ⦃ e =>
      leval e.val = (Q.2.val : Int) + 2 ^ 255 * ((Q.1.val : Int) % 2) ⦄ := by
  obtain ⟨⟨bx, by', bz, -⟩, hz, hx, hy, -⟩ := hp
  rw [pack_same]
  refine WP.spec_mono (PointEncode.ge_pack_spec (unconv p) (PointDecode.tight_fit bx)
    (PointDecode.tight_fit by') (PointDecode.tight_fit bz)) fun e he => ?_
  simp only [unconv] at he
  have ey : ((feV p.y * feV p.z ^ (2 ^ 255 - 21) : Int) : F) = Q.2 := by
    rw [Int.cast_mul, Int.cast_pow, hy, mul_assoc, fermat hz, mul_one]
  have ex : ((feV p.x * feV p.z ^ (2 ^ 255 - 21) : Int) : F) = Q.1 := by
    rw [Int.cast_mul, Int.cast_pow, hx, mul_assoc, fermat hz, mul_one]
  rw [he, ← val_int, ← val_int, ey, ex]

set_option maxRecDepth 100000 in
theorem ct_spec (a b : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.field.compare.ct_eq_32 a b ⦃ r => r = true ↔ a = b ⦄ := by
  have e : crypto.asymmetric.ed25519.field.compare.ct_eq_32 a b =
      nonos_ct.crypto.util.constant_time.compare.ct_eq_32 a b := rfl
  rw [e]
  obtain ⟨r, hr, -⟩ := WP.spec_imp_exists
    (ModCryptoUtilConstantTimeCompareRefinement.crypto_util_constant_time_compare_ct_eq_32_never_fails a b)
  have hr' : nonos_ct.crypto.util.constant_time.compare.ct_eq_32 a b = ok r := hr
  rw [hr']; exact CtCompare.ct_eq_32_answers_equality a b r hr'

set_option maxRecDepth 100000 in
theorem sc_spec (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.scalar.ops.sc_ge s crypto.asymmetric.ed25519.scalar.constants.L ⦃ r =>
      r = false ↔ kN s < Formal.Crypto.Ed25519Verify.L ⦄ := by
  have e : crypto.asymmetric.ed25519.scalar.ops.sc_ge s crypto.asymmetric.ed25519.scalar.constants.L =
      nonos_m_crypto_asymmetric_ed25519_scalar_ops.crypto.asymmetric.ed25519.scalar.ops.sc_ge s
        crypto.asymmetric.ed25519.scalar.constants.L := rfl
  rw [e]
  exact ScGe.sc_ge_below_l s _ (by
    simp [ScGe.nums, crypto.asymmetric.ed25519.scalar.constants.L, Formal.Crypto.Ed25519Verify.Lbytes,
      Array.make])

/-- `ge_unpack` returns a point exactly for a canonical encoding of a curve
    point, and then a representative of that point. -/
theorem unpack_enc (e : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.pack.ge_unpack e ⦃ o =>
      (o = none ∧ ∀ Q : Point, ¬ Enc e Q.1) ∨ ∃ p Q, o = some p ∧ Rep p (Q : Point).1 ∧ Enc e Q.1 ⦄ := by
  rw [unpack_same]
  obtain ⟨o, ho, hs⟩ := WP.spec_imp_exists (PointDecode.ge_unpack_spec e)
  rw [ho]
  simp only [bind_tc_ok, WP.spec_ok]
  rcases o with _ | p
  · refine Or.inl ⟨rfl, fun Q hQ => ?_⟩
    have hc := Q.2
    obtain ⟨⟨X, Y⟩, hQc⟩ := Q
    simp only [Enc] at hQ
    obtain ⟨hy, hpar⟩ := hQ
    have hnone := PointDecodeComplete.ge_unpack_complete e (X.val : Int) (by rw [hy]; exact val_lt Y)
      (by
        rw [modP_iff, hy]; push_cast
        simp only [ZMod.natCast_zmod_val]
        simp only [OnCurve] at hQc; linear_combination hQc)
      (fun h0 => by
        have hv : X.val = 0 := by
          have := val_lt X; rw [Int.emod_eq_of_lt (by positivity) this] at h0; exact_mod_cast h0
        rw [hv] at hpar; omega)
    obtain ⟨o', ho', hn⟩ := WP.spec_imp_exists hnone
    rw [ho] at ho'; cases ho'; exact hn rfl
  · right
    obtain ⟨hy, hc, hz, ht, hpar, bx, by', bz, bt⟩ := hs p rfl
    have hon : OnCurve dD ((feV p.x : F), (feV p.y : F)) := by
      have := (modP_iff _ _).mp hc
      push_cast at this; simp only [OnCurve]; linear_combination this
    refine ⟨conv p, ⟨((feV p.x : F), (feV p.y : F)), hon⟩, rfl, ?_, ?_, ?_⟩
    · have hz' : (feV p.z : F) = 1 := by rw [hz]; simp
      have et := (modP_iff _ _).mp ht
      push_cast at et
      refine ⟨⟨bx, by', bz, bt⟩, ?_, ?_, ?_, ?_⟩ <;> dsimp only [conv] <;> rw [hz']
      · exact one_ne_zero
      · rw [mul_one]
      · rw [mul_one]
      · rw [mul_one]; exact et
    · show leval e.val % 2 ^ 255 = (((feV p.y : F).val : ℕ) : Int)
      rw [val_int]; exact hy.symm
    · show ((e.val[31]!).val : Int) / 128 = (((feV p.x : F).val : ℕ) : Int) % 2
      rw [val_int]; exact hpar.symm

theorem enc_bytes {a a1 : Array Std.U8 32#usize} {Q Q1 : F × F}
    (h : leval a.val = (Q.2.val : Int) + 2 ^ 255 * ((Q.1.val : Int) % 2))
    (h1 : leval a1.val = (Q1.2.val : Int) + 2 ^ 255 * ((Q1.1.val : Int) % 2)) :
    a = a1 ↔ Q.2.val = Q1.2.val ∧ Q.1.val % 2 = Q1.1.val % 2 := by
  rw [FieldEqual.bytes_eq, h, h1]
  have := val_lt Q.2
  have := val_lt Q1.2
  unfold P at *
  omega

open EdwardsGroup in
/-- `verify_equation` accepts exactly when S < L, the key and R encode
    curve points A and R canonically, neither of order dividing 8, and
    [S]B = R + [k]A. -/
theorem verify_equation_spec (pub r s k : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.equation.verify_equation pub r s k ⦃ b =>
      b = true ↔ kN s < Formal.Crypto.Ed25519Verify.L ∧ ∃ A R : Point, Enc pub A.1 ∧ Enc r R.1 ∧
        8 • A ≠ 0 ∧ 8 • R ≠ 0 ∧ kN s • B = R + kN k • A ⦄ := by
  unfold crypto.asymmetric.ed25519.equation.verify_equation
  step with sc_spec s as ⟨b, hb⟩
  split
  · rename_i hbt
    simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and]
    intro hlt; rw [hbt] at hb; exact absurd (hb.mpr hlt) (by decide)
  · rename_i hbf
    have hlt : kN s < Formal.Crypto.Ed25519Verify.L := hb.mp (by simpa using hbf)
    step with unpack_enc pub as ⟨o, ho⟩
    split
    · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and, not_exists]
      rcases ho with ⟨-, hn⟩ | ⟨_, _, h, -⟩
      · exact fun _ A _ hA => absurd hA (hn A)
      · cases h
    · rename_i p
      rcases ho with ⟨h, -⟩ | ⟨p', A, hpe, hpA, hA⟩
      · cases h
      simp only [Option.some.injEq] at hpe; subst hpe
      step with unpack_enc r as ⟨o1, ho1⟩
      split
      · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and, not_exists]
        rcases ho1 with ⟨-, hn⟩ | ⟨_, _, h, -⟩
        · exact fun _ _ R _ hR => absurd hR (hn R)
        · cases h
      · rename_i p1
        rcases ho1 with ⟨h, -⟩ | ⟨p1', R, hpe, hpR, hR⟩
        · cases h
        simp only [Option.some.injEq] at hpe; subst hpe
        have uA : ∀ A' : Point, Enc pub A'.1 → A' = A := fun A' h =>
          Subtype.ext (enc_unique A'.2 A.2 h hA)
        have uR : ∀ R' : Point, Enc r R'.1 → R' = R := fun R' h =>
          Subtype.ext (enc_unique R'.2 R.2 h hR)
        step with PointLadderValue.large_order_value p A hpA as ⟨b1, hb1⟩
        split
        · rename_i hb1t
          step with PointLadderValue.large_order_value p1 R hpR as ⟨b2, hb2⟩
          split
          · rename_i hb2t
            step with PointLadderValue.base_ct_value s as ⟨sb, hsb⟩
            step with PointLadderValue.vartime_value p A k hpA as ⟨ka, hka⟩
            refine PointLadderValue.add_then p1 ka R.1 (kN k • A).1 hpR hka R.2 (kN k • A).2 _ _
              fun rp3 hrp3 => ?_
            step with pack_enc sb _ hsb as ⟨a, ha⟩
            step with pack_enc rp3 (R + kN k • A).1 hrp3 as ⟨a1, ha1⟩
            step with ct_spec a a1 as ⟨res, hres⟩
            rw [hres, enc_bytes ha ha1]
            constructor
            · intro ⟨hy, hp⟩
              refine ⟨hlt, A, R, hA, hR, hb1.mp hb1t, hb2.mp hb2t, ?_⟩
              exact Subtype.ext (enc_inj (Subtype.property _) (Subtype.property _)
                (by rw [← ZMod.natCast_zmod_val (kN s • B).1.2, ← ZMod.natCast_zmod_val (R + kN k • A).1.2, hy]) hp)
            · rintro ⟨-, A', R', hA', hR', -, -, heq⟩
              rw [uA A' hA', uR R' hR'] at heq
              rw [heq]; exact ⟨rfl, rfl⟩
          · rename_i hb2f
            simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and, not_exists]
            intro _ A' R' _ hR' _ h8 _
            rw [uR R' hR'] at h8
            exact hb2f (by simpa using hb2.mpr h8)
        · rename_i hb1f
          simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and, not_exists]
          intro _ A' R' hA' _ h8 _ _
          rw [uA A' hA'] at h8
          exact hb1f (by simpa using hb1.mpr h8)

end NonosExtraction.PointVerify
