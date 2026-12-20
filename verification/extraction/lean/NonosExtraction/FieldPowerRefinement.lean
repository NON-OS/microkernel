/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The field powers of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/field/power.rs.

`fe_invert_spec`: for limbs within 3 * 2^25 of zero, `fe_invert` never
fails and gives z^(p - 2) mod p, the inverse of z when z is not zero mod p.
`fe_pow2523_spec`: `fe_pow2523` gives z^((p - 5) / 8) = z^(2^252 - 3), the
power the square root of the point decoder takes. Both results are again
within the bounds `fe_mul` takes.

The proof tracks the exponent of z through the shared addition chain
(`pow_2_250_spec`), with the squaring loop proved once (`sq_n_pow`) and
each product and square taken from `FieldMulRefinement.lean`.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519FieldPower.Funs
import NonosExtraction.FieldMulRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_field_power

set_option linter.hashCommand false

namespace NonosExtraction.FieldPower
open NonosExtraction.FieldTobytes NonosExtraction.FieldMul

set_option maxRecDepth 100000 in
/-- The power crate carries its own copy of `fe_mul`; it is the one
    `FieldMulRefinement.lean` proves. -/
theorem mul_same (a b : Fe) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b =
      nonos_m_crypto_asymmetric_ed25519_field_arithmetic.crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b := by
  rfl

theorem tight_fit {f : Fe} (h : Tight f) : Fit f := fun i hi => by
  have := h i hi; omega

/-- `feV x` is `feV z ^ k` mod p, with x within the bounds `fe_mul` takes. -/
def Pow (x z : Fe) (k : Nat) : Prop := Fit x ∧ feV x ≡ feV z ^ k [ZMOD P]

theorem mul_pow (a b z : Fe) (ka kb : Nat) (ha : Pow a z ka) (hb : Pow b z kb) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r => Pow r z (ka + kb) ⦄ := by
  rw [mul_same]
  apply WP.spec_mono (fe_mul_spec a b ha.1 hb.1)
  intro r ⟨hv, ht⟩
  refine ⟨tight_fit ht, ?_⟩
  have : feV r ≡ feV a * feV b [ZMOD P] := hv
  rw [pow_add]
  exact this.trans (ha.2.mul hb.2)

theorem sq_pow (a z : Fe) (k : Nat) (ha : Pow a z k) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq a ⦃ r => Pow r z (k * 2) ⦄ := by
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_sq
  have := mul_pow a a z k k ha ha
  rwa [show k + k = k * 2 by ring] at this

theorem sq_n_loop_pow (z : Fe) (k : Nat) (n i : U32) (t : Fe) (hi : 1 ≤ i.val ∧ i.val ≤ n.val)
    (ht : Pow t z (k * 2 ^ i.val)) :
    crypto.asymmetric.ed25519.field.power.fe_sq_n_loop n t i ⦃ r => Pow r z (k * 2 ^ n.val) ⦄ := by
  unfold crypto.asymmetric.ed25519.field.power.fe_sq_n_loop
  apply loop.spec_decr_nat (fun (x : Fe × U32) => n.val - x.2.val)
    (fun (x : Fe × U32) => 1 ≤ x.2.val ∧ x.2.val ≤ n.val ∧ Pow x.1 z (k * 2 ^ x.2.val))
  · rintro ⟨u, j⟩ ⟨h1, h2, h3⟩
    simp only at h1 h2 h3 ⊢
    unfold crypto.asymmetric.ed25519.field.power.fe_sq_n_loop.body
    by_cases hj : j < n
    · simp only [hj, if_true]
      step with sq_pow u z (k * 2 ^ j.val) h3 as ⟨u2, hu2⟩
      step as ⟨j2, hj2⟩
      have hj' : j.val < n.val := by scalar_tac
      refine ⟨by omega, by omega, ?_, by omega⟩
      rw [hj2, pow_succ, ← mul_assoc]; exact hu2
    · simp only [hj, if_false, WP.spec_ok]
      have : j.val = n.val := by scalar_tac
      rw [← this]; exact h3
  · exact ⟨hi.1, hi.2, ht⟩

theorem sq_n_pow (a z : Fe) (k : Nat) (n : U32) (hn : 1 ≤ n.val) (ha : Pow a z k) :
    crypto.asymmetric.ed25519.field.power.fe_sq_n a n ⦃ r => Pow r z (k * 2 ^ n.val) ⦄ := by
  unfold crypto.asymmetric.ed25519.field.power.fe_sq_n
  step with sq_pow a z k ha as ⟨t, ht⟩
  exact sq_n_loop_pow z k n 1#u32 t ⟨by simp, by simp; omega⟩ (by simpa using ht)

theorem pow_congr {x z : Fe} {k k' : Nat} (h : Pow x z k) (e : k = k') : Pow x z k' := e ▸ h

theorem pow_2_250_spec (z : Fe) (hz : Fit z) :
    crypto.asymmetric.ed25519.field.power.fe_pow_2_250 z
      ⦃ p => Pow p.1 z 11 ∧ Pow p.2 z (2 ^ 250 - 1) ⦄ := by
  have p1 : Pow z z 1 := ⟨hz, by simp⟩
  unfold crypto.asymmetric.ed25519.field.power.fe_pow_2_250
  step with sq_pow z z 1 p1 as ⟨z2, h2⟩
  step with sq_n_pow z2 z _ 2#u32 (by simp) h2 as ⟨z8, h8⟩
  step with mul_pow z8 z z _ _ h8 p1 as ⟨z9, h9⟩
  step with mul_pow z9 z2 z _ _ h9 h2 as ⟨z11, h11⟩
  step with sq_pow z11 z _ h11 as ⟨z22, h22⟩
  step with mul_pow z22 z9 z _ _ h22 h9 as ⟨z5, h5⟩
  step with sq_n_pow z5 z _ 5#u32 (by simp) h5 as ⟨f, hf⟩
  step with mul_pow f z5 z _ _ hf h5 as ⟨z10, h10⟩
  step with sq_n_pow z10 z _ 10#u32 (by simp) h10 as ⟨f1, hf1⟩
  step with mul_pow f1 z10 z _ _ hf1 h10 as ⟨z20, h20⟩
  step with sq_n_pow z20 z _ 20#u32 (by simp) h20 as ⟨f2, hf2⟩
  step with mul_pow f2 z20 z _ _ hf2 h20 as ⟨z40, h40⟩
  step with sq_n_pow z40 z _ 10#u32 (by simp) h40 as ⟨f3, hf3⟩
  step with mul_pow f3 z10 z _ _ hf3 h10 as ⟨z50, h50⟩
  step with sq_n_pow z50 z _ 50#u32 (by simp) h50 as ⟨f4, hf4⟩
  step with mul_pow f4 z50 z _ _ hf4 h50 as ⟨z100, h100⟩
  step with sq_n_pow z100 z _ 100#u32 (by simp) h100 as ⟨f5, hf5⟩
  step with mul_pow f5 z100 z _ _ hf5 h100 as ⟨z200, h200⟩
  step with sq_n_pow z200 z _ 50#u32 (by simp) h200 as ⟨f6, hf6⟩
  step with mul_pow f6 z50 z _ _ hf6 h50 as ⟨z250, h250⟩
  exact ⟨pow_congr h11 (by norm_num), pow_congr h250 (by norm_num)⟩

theorem fe_invert_spec (z : Fe) (hz : Fit z) :
    crypto.asymmetric.ed25519.field.power.fe_invert z ⦃ r => Pow r z (2 ^ 255 - 21) ⦄ := by
  unfold crypto.asymmetric.ed25519.field.power.fe_invert
  step with pow_2_250_spec z hz
  step with sq_n_pow z_250_0 z _ 5#u32 (by simp) ‹Pow z_250_0 z _› as ⟨f, hf⟩
  exact WP.spec_mono (mul_pow f z11 z _ _ hf ‹Pow z11 z _›) fun r h => pow_congr h (by norm_num)

theorem fe_pow2523_spec (z : Fe) (hz : Fit z) :
    crypto.asymmetric.ed25519.field.power.fe_pow2523 z ⦃ r => Pow r z (2 ^ 252 - 3) ⦄ := by
  unfold crypto.asymmetric.ed25519.field.power.fe_pow2523
  step with pow_2_250_spec z hz
  step with sq_n_pow z_250_0 z _ 2#u32 (by simp) ‹Pow z_250_0 z _› as ⟨f, hf⟩
  exact WP.spec_mono (mul_pow f z z _ 1 hf ⟨hz, by simp⟩) fun r h => pow_congr h (by norm_num)

#print axioms fe_invert_spec
#print axioms fe_pow2523_spec

end NonosExtraction.FieldPower
