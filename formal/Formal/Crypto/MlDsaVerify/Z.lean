/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The z part of an ML-DSA-65 signature (MlDsaVerify.lean): `polyz_unpack` and
`poly_chknorm` of third_party/pqclean/crypto_sign/ml-dsa-65/clean/poly.c.

- unpack_inj, zdec_inj: the z bytes are rebuilt from the z values;
- chk_iff: the norm check on z = GAMMA1 - u is BETA < u < 2 GAMMA1 - BETA.
-/

namespace Formal.Crypto.MlDsaVerify

def GAMMA1 : Int := 2 ^ 19
def BETA : Int := 196

/-- `polyz_unpack`, one group of 5 bytes to two 20-bit values. -/
def unpack (a0 a1 a2 a3 a4 : Nat) : Nat × Nat :=
  ((a0 + 256 * a1 + 65536 * a2) % 2 ^ 20, a2 / 16 + 16 * a3 + 4096 * a4)

def zdec : List Nat → List Nat
  | a0 :: a1 :: a2 :: a3 :: a4 :: t => let u := unpack a0 a1 a2 a3 a4; u.1 :: u.2 :: zdec t
  | _ => []

def Bytes (xs : List Nat) : Prop := ∀ x ∈ xs, x < 256

/-- `poly_chknorm` with bound GAMMA1 - BETA on z = GAMMA1 - u. -/
def chk (u : Nat) : Bool := decide ((GAMMA1 - u).natAbs < (GAMMA1 - BETA).natAbs)

theorem unpack_inj {a0 a1 a2 a3 a4 b0 b1 b2 b3 b4 : Nat} (h0 : a0 < 256) (h1 : a1 < 256) (h2 : a2 < 256)
    (h3 : a3 < 256) (g0 : b0 < 256) (g1 : b1 < 256) (g2 : b2 < 256) (g3 : b3 < 256)
    (e : unpack a0 a1 a2 a3 a4 = unpack b0 b1 b2 b3 b4) :
    a0 = b0 ∧ a1 = b1 ∧ a2 = b2 ∧ a3 = b3 ∧ a4 = b4 := by
  simp only [unpack, Prod.mk.injEq] at e
  omega

theorem zdec_inj : ∀ (n : Nat) (xs ys : List Nat), xs.length = 5 * n → ys.length = 5 * n → Bytes xs →
    Bytes ys → zdec xs = zdec ys → xs = ys
  | 0, xs, ys, hx, hy, _, _, _ => by
    match xs, ys, hx, hy with
    | [], [], _, _ => rfl
  | n + 1, xs, ys, hx, hy, ha, hb, e => by
    match xs, ys, hx, hy with
    | a0 :: a1 :: a2 :: a3 :: a4 :: t, b0 :: b1 :: b2 :: b3 :: b4 :: t', hx, hy =>
      simp only [zdec, List.cons.injEq] at e
      obtain ⟨r0, r1, r2, r3, r4⟩ := unpack_inj (ha a0 (by simp)) (ha a1 (by simp)) (ha a2 (by simp))
        (ha a3 (by simp)) (hb b0 (by simp)) (hb b1 (by simp)) (hb b2 (by simp)) (hb b3 (by simp))
        (Prod.ext e.1 e.2.1)
      subst r0 r1 r2 r3 r4
      rw [zdec_inj n t t' (by simp at hx; omega) (by simp at hy; omega) (fun x hx => ha x (by simp [hx]))
        (fun x hx => hb x (by simp [hx])) e.2.2]

theorem chk_iff (u : Nat) : chk u = true ↔ 196 < u ∧ u < 2 ^ 20 - 196 := by
  simp only [chk, GAMMA1, BETA, decide_eq_true_eq]
  omega

end Formal.Crypto.MlDsaVerify
