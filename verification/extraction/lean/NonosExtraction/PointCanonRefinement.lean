/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The first check of the kernel Ed25519 point decoder (F-11, NKA-2026-169) on
the extracted code of src/crypto/asymmetric/ed25519/point/canon.rs:
`ge_unpack` in pack.rs calls `below_p` before it decodes y.

- `below_p_loop_spec`: the loop over bytes 1 to 30 ends true exactly when it
  started true and every one of them is 0xff;
- `below_p_refines`: `below_p` never fails and refuses exactly 0xed or more,
  thirty 0xff and 0x7f under the sign bit;
- `below_p_spec`: so it says yes exactly when the 255-bit y the bytes encode,
  read little-endian, is below p = 2^255 - 19.

What these do not say: that `ge_unpack` calls it (pack.rs does not extract
cleanly: the field arithmetic it calls leaves holes); the square root, the
refusal of x = 0 with the sign bit set, and the curve.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519PointCanon.Funs
import Formal.Crypto.Ed25519Verify.Scalar
import Mathlib.Tactic

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_point_canon

set_option linter.hashCommand false

namespace NonosExtraction.PointCanon

open Formal.Crypto.Ed25519Verify

def nums (s : Array Std.U8 32#usize) : List Nat := s.val.map (·.val)

/-- The prime of the field, p = 2^255 - 19. -/
def P : Nat := 2 ^ 255 - 19

theorem le_lt : ∀ l : List Nat, Bytes l → le l < 256 ^ l.length
  | [], _ => by simp [le]
  | x :: xs, h => by
    have hx : x < 256 := h x (by simp)
    have ih := le_lt xs (fun y hy => h y (by simp [hy]))
    simp only [le, List.length_cons, pow_succ]
    nlinarith

theorem le_max : ∀ l : List Nat, Bytes l → (le l = 256 ^ l.length - 1 ↔ ∀ x ∈ l, x = 255)
  | [], _ => by simp [le]
  | x :: xs, h => by
    have hx : x < 256 := h x (by simp)
    have hb : Bytes xs := fun y hy => h y (by simp [hy])
    have ih := le_max xs hb
    have hl := le_lt xs hb
    have hp : 1 ≤ 256 ^ xs.length := Nat.one_le_pow _ _ (by norm_num)
    simp only [le, List.length_cons, pow_succ, List.mem_cons, forall_eq_or_imp]
    rw [← ih]
    constructor
    · intro e
      have : x = 255 ∧ le xs = 256 ^ xs.length - 1 := by omega
      exact this
    · rintro ⟨rfl, e⟩
      omega

theorem le_append (xs : List Nat) (t : Nat) : le (xs ++ [t]) = le xs + 256 ^ xs.length * t := by
  induction xs with
  | nil => simp [le]
  | cons x xs ih => simp only [List.cons_append, le, ih, List.length_cons, pow_succ]; ring

/-- The 255-bit y of `a :: mid ++ [t]`, the bytes of an encoding, is below p
exactly when they are not 0xed or more, thirty 0xff and 0x7f under the sign. -/
theorem below_iff (a t : Nat) (mid : List Nat) (hm : mid.length = 30) (ha : a < 256)
    (hb : Bytes mid) :
    le (a :: (mid ++ [t])) % 2 ^ 255 < P ↔ ¬ (t % 128 = 127 ∧ 237 ≤ a ∧ ∀ x ∈ mid, x = 255) := by
  rw [← le_max mid hb, hm]
  have hl := le_lt mid hb
  rw [hm] at hl
  simp only [le, le_append, hm, P]
  norm_num at hl ⊢
  omega

theorem below_iff_getD (l : List Nat) (hl : l.length = 32) (hb : Bytes l) :
    le l % 2 ^ 255 < P ↔ ¬ (l.getD 31 0 % 128 = 127 ∧ 237 ≤ l.getD 0 0 ∧
      ∀ j, 1 ≤ j → j < 31 → l.getD j 0 = 255) := by
  obtain ⟨a, rest, rfl⟩ : ∃ a rest, l = a :: rest := by
    cases l with
    | nil => simp at hl
    | cons a rest => exact ⟨a, rest, rfl⟩
  have hr : rest ≠ [] := by intro h; simp [h] at hl
  have e := List.dropLast_append_getLast hr
  set mid := rest.dropLast
  set t := rest.getLast hr
  have hm : mid.length = 30 := by simp [mid]; simp at hl; omega
  have hbm : Bytes mid := fun x hx => hb x (by
    simp only [List.mem_cons]; right; rw [← e]; exact List.mem_append_left _ hx)
  rw [← e, below_iff a t mid hm (hb a (by simp)) hbm]
  have g31 : (a :: (mid ++ [t])).getD 31 0 = t := by
    simp [List.getD_eq_getElem?_getD, hm]
  have mem : (∀ x ∈ mid, x = 255) ↔ ∀ j, 1 ≤ j → j < 31 → (a :: (mid ++ [t])).getD j 0 = 255 := by
    constructor
    · intro h j h1 h2
      obtain ⟨k, rfl⟩ : ∃ k, j = k + 1 := ⟨j - 1, by omega⟩
      have hk : k < mid.length := by omega
      have : (a :: (mid ++ [t])).getD (k + 1) 0 = mid[k] := by
        rw [List.getD_cons_succ, List.getD_append _ _ _ _ hk, List.getD_eq_getElem _ _ hk]
      rw [this]
      exact h _ (List.getElem_mem hk)
    · intro h x hx
      obtain ⟨k, hk, rfl⟩ := List.getElem_of_mem hx
      have := h (k + 1) (by omega) (by omega)
      rwa [List.getD_cons_succ, List.getD_append _ _ _ _ hk, List.getD_eq_getElem _ _ hk] at this
  rw [g31, mem]
  simp

/-- The bytes `1 ≤ j < k` are 0xff. -/
def Ff (s : Array Std.U8 32#usize) (k : Nat) : Prop :=
  ∀ j, 1 ≤ j → j < k → (nums s).getD j 0 = 255

def Inv (s : Array Std.U8 32#usize) (top : Bool) (st : Bool × Std.Usize) : Prop :=
  1 ≤ st.2.val ∧ st.2.val ≤ 31 ∧ (st.1 = true ↔ top = true ∧ Ff s st.2.val)

theorem below_p_loop_spec (s : Array Std.U8 32#usize) (top : Bool) (st : Bool × Std.Usize)
    (hst : Inv s top st) :
    crypto.asymmetric.ed25519.point.canon.below_p_loop s st.1 st.2 ⦃ r =>
      r = true ↔ top = true ∧ Ff s 31 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.canon.below_p_loop
  apply loop.spec_decr_nat (measure := fun y => 31 - y.2.val) (inv := Inv s top)
  · rintro ⟨at_top, i⟩ ⟨h1, h31, hinv⟩
    dsimp only at h1 h31 hinv ⊢
    unfold crypto.asymmetric.ed25519.point.canon.below_p_loop.body
    split
    · rename_i hlt
      have hi : i.val < 31 := by scalar_tac
      step as ⟨b, hb⟩
      have hj : (nums s).getD i.val 0 = b.val := by
        have : i.val < s.val.length := by simp; omega
        simp [nums, hb, List.getElem?_eq_getElem this]
      have hff : Ff s (i.val + 1) ↔ Ff s i.val ∧ b.val = 255 := by
        constructor
        · intro h
          exact ⟨fun j h1 h2 => h j h1 (by omega), hj ▸ h i.val (by omega) (by omega)⟩
        · rintro ⟨h, hb'⟩ j hj1 hj2
          by_cases e : j = i.val
          · rw [e, hj, hb']
          · exact h j hj1 (by omega)
      split
      · rename_i hne
        step as ⟨i2, hi2⟩
        unfold Inv
        dsimp only
        refine ⟨⟨by omega, by omega, ?_⟩, by omega⟩
        rw [hi2, hff]
        have hne' : b ≠ 255#u8 := by simpa using hne
        have : b.val ≠ 255 := fun h => hne' (UScalar.eq_of_val_eq (by simpa using h))
        simp [this]
      · rename_i heq
        step as ⟨i2, hi2⟩
        unfold Inv
        dsimp only
        refine ⟨⟨by omega, by omega, ?_⟩, by omega⟩
        rw [hi2, hff, hinv]
        have : b.val = 255 := by
          simp only [bne_iff_ne, ne_eq, Decidable.not_not] at heq
          rw [heq]; rfl
        simp [this]
    · rename_i hge
      have e : i.val = 31 := by scalar_tac
      simp only [WP.spec_ok]
      rw [← e]; exact hinv
  · exact hst

/-- `below_p` never fails and refuses exactly the bytes of p and above:
0xed or more, thirty 0xff and 0x7f under the sign bit. -/
theorem below_p_refines (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.canon.below_p s ⦃ b =>
      b = true ↔ ¬ ((nums s).getD 31 0 % 128 = 127 ∧ 237 ≤ (nums s).getD 0 0 ∧ Ff s 31) ⦄ := by
  have g : ∀ j (h : j < 32), (nums s).getD j 0 = (s.val[j]'(by simp; omega)).val := by
    intro j h
    have : j < s.val.length := by simp; omega
    simp [nums, List.getElem?_eq_getElem this]
  unfold crypto.asymmetric.ed25519.point.canon.below_p
  step as ⟨x, hx⟩
  step as ⟨y, hy⟩
  have h31 : (nums s).getD 31 0 = x.val := by rw [g 31 (by omega), hx]
  have hy' : y.val = x.val % 128 := by
    rw [hy, UScalar.val_and]
    exact Nat.and_two_pow_sub_one_eq_mod x.val 7
  have ff1 : Ff s 1 := fun j h1 h2 => absurd h2 (by omega)
  by_cases e : y = 127#u8
  · simp only [e, if_true]
    step as ⟨z, hz⟩
    have h0 : (nums s).getD 0 0 = z.val := by rw [g 0 (by omega), hz]
    step with below_p_loop_spec s (decide (z ≥ 237#u8)) (decide (z ≥ 237#u8), 1#usize)
      ⟨by simp, by simp, by simp [ff1]⟩ as ⟨r, hr⟩
    have hm : x.val % 128 = 127 := by rw [← hy', e]; rfl
    rw [h31, h0, hm]
    simp only [decide_eq_true_eq] at hr
    have : z ≥ 237#u8 ↔ 237 ≤ z.val := by simp [UScalar.le_equiv]
    by_cases hr' : r = true <;> simp_all
  · simp only [e, if_false, bind_tc_ok]
    step with below_p_loop_spec s false (false, 1#usize) ⟨by simp, by simp, by simp⟩ as ⟨r, hr⟩
    have hm : x.val % 128 ≠ 127 := by
      intro h; apply e; exact UScalar.eq_of_val_eq (by rw [hy', h]; rfl)
    rw [h31]
    simp_all

/-- `below_p` says yes exactly when the 255-bit y of the encoding is below
p: the check `ge_unpack` runs before it decodes y. -/
theorem below_p_spec (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.canon.below_p s ⦃ b =>
      b = true ↔ le (nums s) % 2 ^ 255 < P ⦄ := by
  have hl : (nums s).length = 32 := by simp [nums]
  have hb : Bytes (nums s) := fun x hx => by
    simp only [nums, List.mem_map] at hx; obtain ⟨y, _, rfl⟩ := hx; simpa using y.hBounds
  step with below_p_refines s as ⟨b, hb'⟩
  rw [below_iff_getD _ hl hb]
  exact hb'

#print axioms below_p_loop_spec
#print axioms below_p_refines
#print axioms below_p_spec

end NonosExtraction.PointCanon
