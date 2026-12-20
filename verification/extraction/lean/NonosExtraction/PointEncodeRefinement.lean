/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The point encoder of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/point/pack.rs.

`ge_pack_spec`: for coordinates within the bounds `fe_mul` takes, `ge_pack`
never fails, and the 32 bytes it writes are, little-endian, the canonical
value of y Z^(p - 2) mod p plus 2^255 times the parity of x Z^(p - 2) mod
p: the RFC 8032 encoding of the affine point when Z is not zero mod p.

The top byte of the canonical value is below 128 (`leval_ge`), so the
sign bit is set by an OR that adds 128 exactly (`or_top`), and writing
one byte changes the value by that byte times 256^31 (`leval_set`).
-/
import NonosExtraction.PointDecodeRefinement

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointEncode

open nonos_m_crypto_asymmetric_ed25519_point_pack
open NonosExtraction.FieldTobytes (leval P feV Limbs)
open NonosExtraction.FieldMul (Tight Fit)
open NonosExtraction.PointDecode (Fe mul_spec odd_spec fit_limbs tight_fit)

set_option maxRecDepth 100000 in
theorem invert_same (a : Fe) :
    crypto.asymmetric.ed25519.field.power.fe_invert a =
      nonos_m_crypto_asymmetric_ed25519_field_power.crypto.asymmetric.ed25519.field.power.fe_invert a := by
  rfl

set_option maxRecDepth 100000 in
theorem tobytes_same (a : Fe) :
    crypto.asymmetric.ed25519.field.tobytes.fe_tobytes a =
      nonos_m_crypto_asymmetric_ed25519_field_tobytes.crypto.asymmetric.ed25519.field.tobytes.fe_tobytes a := by
  rfl

@[step] theorem invert_spec (a : Fe) (ha : Fit a) :
    crypto.asymmetric.ed25519.field.power.fe_invert a ⦃ r =>
      feV r % P = feV a ^ (2 ^ 255 - 21) % P ∧ Fit r ⦄ := by
  rw [invert_same]
  exact WP.spec_mono (FieldPower.fe_invert_spec a ha) fun r ⟨h1, h2⟩ => ⟨h2, h1⟩

@[step] theorem tobytes_spec (a : Fe) (ha : Limbs a) :
    crypto.asymmetric.ed25519.field.tobytes.fe_tobytes a ⦃ s => leval s.val = feV a % P ⦄ := by
  rw [tobytes_same]; exact FieldTobytes.fe_tobytes_spec a ha

theorem leval_nonneg : ∀ l : List Std.U8, 0 ≤ leval l
  | [] => by simp [leval]
  | x :: xs => by have := leval_nonneg xs; simp only [leval]; omega

theorem leval_ge : ∀ (l : List Std.U8) (k : Nat), k < l.length → 256 ^ k * (l[k]!).val ≤ leval l
  | [], _, h => by simp at h
  | x :: xs, 0, _ => by have := leval_nonneg xs; simp [leval]; omega
  | x :: xs, k + 1, h => by
    have := leval_ge xs k (by simpa using h)
    simp only [leval, List.getElem!_cons_succ, pow_succ]
    have : 0 ≤ (x.val : Int) := by omega
    nlinarith

theorem leval_set : ∀ (l : List Std.U8) (k : Nat) (v : Std.U8), k < l.length →
    leval (l.set k v) = leval l + 256 ^ k * ((v.val : Int) - (l[k]!).val)
  | [], _, _, h => by simp at h
  | x :: xs, 0, v, _ => by simp [leval]; ring
  | x :: xs, k + 1, v, h => by
    simp only [List.set_cons_succ, leval, List.getElem!_cons_succ,
      leval_set xs k v (by simpa using h)]
    ring

theorem or_top (a : Nat) (ha : a < 128) : a ||| 128 = a + 128 := by
  have : ∀ x : Fin 128, x.val ||| 128 = x.val + 128 := by decide
  exact this ⟨a, ha⟩

/-- `ge_pack` writes y Z^(p - 2) as its canonical 255-bit value and the
    parity of x Z^(p - 2) in the top bit. -/
theorem ge_pack_spec (p : crypto.asymmetric.ed25519.point.types.GeP3)
    (hx : Fit p.x) (hy : Fit p.y) (hz : Fit p.z) :
    crypto.asymmetric.ed25519.point.pack.ge_pack p ⦃ r =>
      leval r.val = feV p.y * feV p.z ^ (2 ^ 255 - 21) % P +
        2 ^ 255 * (feV p.x * feV p.z ^ (2 ^ 255 - 21) % P % 2) ⦄ := by
  unfold crypto.asymmetric.ed25519.point.pack.ge_pack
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
  have hxz : feV x % P = feV p.x * feV p.z ^ (2 ^ 255 - 21) % P := by
    rw [x_post1, Int.mul_emod, z_inv_post1, ← Int.mul_emod]
  have hyz : feV y % P = feV p.y * feV p.z ^ (2 ^ 255 - 21) % P := by
    rw [y_post1, Int.mul_emod, z_inv_post1, ← Int.mul_emod]
  have hsv : sign.val = b.toNat := by
    rw [sign_post1]; cases b <;> simp_all [Nat.and_one_is_mod]
  have hi1 : i1.val = 128 * b.toNat := by
    rw [i1_post1, hsv]; cases b <;> simp [U8.size, U8.numBits]
  have hP : P < 2 ^ 255 := by unfold P; norm_num
  have hlen : 31 < s.val.length := by simp
  have hge := leval_ge s.val 31 hlen
  have hPpos : 0 < P := by unfold P; norm_num
  have hlt : leval s.val < P := by rw [s_post]; exact Int.emod_lt_of_pos _ hPpos
  have e2 : (s.val[31]!) = i2 := by rw [i2_post]; simp [getElem!_pos]
  have h31 : i2.val < 128 := by
    rw [e2] at hge
    omega
  have hi3 : i3.val = i2.val + 128 * b.toNat := by
    rw [i3_post1]; simp only [UScalar.val_or, hi1]
    cases b
    · simp
    · simp [or_top _ h31]
  rw [r_post]
  simp only [Array.set_val_eq]
  show leval (s.val.set 31 i3) = _
  rw [leval_set s.val 31 i3 hlen, s_post, hi3, e2, hyz, ← hxz]
  cases b <;> simp at b_post ⊢ <;> omega

#print axioms ge_pack_spec

end NonosExtraction.PointEncode
