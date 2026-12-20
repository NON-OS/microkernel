/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The limb sum and difference of the Ed25519 field (F-11) on the extracted
code of src/crypto/asymmetric/ed25519/field/add.rs.

- `fe_add_spec`, `fe_sub_spec`: while each limb result fits an i32, the
  function never fails and adds, or subtracts, limb by limb, with no carry.

What these do not say: that the callers keep the limbs in that bound; the
value mod p of a field element.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519FieldAdd.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_field_add

set_option linter.hashCommand false

namespace NonosExtraction.FieldAdd

abbrev Fe := crypto.asymmetric.ed25519.field.types.Fe

def limb (a : Fe) (i : Nat) : Int := (a.val.getD i 0#i32).val

theorem limb_set (r : Fe) (i : Std.Usize) (v : Std.I32) (hi : i.val < 10) (j : Nat) :
    limb (r.set i v) j = if j = i.val then v.val else limb r j := by
  unfold limb
  rw [Std.Array.set_val_eq]
  by_cases e : j = i.val
  · subst e; simp [List.getD_eq_getElem?_getD, hi]
  · simp [List.getD_eq_getElem?_getD, Ne.symm e, e]

def Inv (a b : Fe) (op : Int → Int → Int) (st : Fe × Fe × Fe × Std.Usize) : Prop :=
  st.1 = a ∧ st.2.1 = b ∧ st.2.2.2.val ≤ 10 ∧
    ∀ j < st.2.2.2.val, limb st.2.2.1 j = op (limb a j) (limb b j)

theorem fe_add_loop_spec (a b : Fe) (st : Fe × Fe × Fe × Std.Usize) (hst : Inv a b (· + ·) st)
    (hb : ∀ i < 10, I32.min ≤ limb a i + limb b i ∧ limb a i + limb b i ≤ I32.max) :
    crypto.asymmetric.ed25519.field.add.fe_add_loop st.1 st.2.1 st.2.2.1 st.2.2.2 ⦃ r =>
      ∀ j < 10, limb r j = limb a j + limb b j ⦄ := by
  unfold crypto.asymmetric.ed25519.field.add.fe_add_loop
  apply loop.spec_decr_nat (measure := fun y => 10 - y.2.2.2.val) (inv := Inv a b (· + ·))
  · rintro ⟨a1, b1, r, i⟩ ⟨ha, hb1, hi, hr⟩
    dsimp only at ha hb1 hi hr ⊢
    subst ha hb1
    unfold crypto.asymmetric.ed25519.field.add.fe_add_loop.body
    split
    · rename_i hlt
      have hi10 : i.val < 10 := by scalar_tac
      step as ⟨x, hx⟩
      step as ⟨y, hy⟩
      have lx : x.val = limb a1 i.val := by simp [limb, hx, List.getD_eq_getElem?_getD, hi10]
      have ly : y.val = limb b1 i.val := by simp [limb, hy, List.getD_eq_getElem?_getD, hi10]
      have := hb i.val hi10
      step as ⟨z, hz⟩
      step as ⟨r1, hr1⟩
      step as ⟨i1, hi1⟩
      unfold Inv
      dsimp only
      refine ⟨⟨rfl, rfl, by omega, fun j hj => ?_⟩, by omega⟩
      rw [hr1, limb_set _ _ _ hi10]
      split
      · rename_i e; rw [e, hz, lx, ly]
      · exact hr j (by omega)
    · have e : i.val = 10 := by scalar_tac
      simp only [WP.spec_ok]
      rw [← e]; exact hr
  · exact hst

theorem fe_sub_loop_spec (a b : Fe) (st : Fe × Fe × Fe × Std.Usize) (hst : Inv a b (· - ·) st)
    (hb : ∀ i < 10, I32.min ≤ limb a i - limb b i ∧ limb a i - limb b i ≤ I32.max) :
    crypto.asymmetric.ed25519.field.add.fe_sub_loop st.1 st.2.1 st.2.2.1 st.2.2.2 ⦃ r =>
      ∀ j < 10, limb r j = limb a j - limb b j ⦄ := by
  unfold crypto.asymmetric.ed25519.field.add.fe_sub_loop
  apply loop.spec_decr_nat (measure := fun y => 10 - y.2.2.2.val) (inv := Inv a b (· - ·))
  · rintro ⟨a1, b1, r, i⟩ ⟨ha, hb1, hi, hr⟩
    dsimp only at ha hb1 hi hr ⊢
    subst ha hb1
    unfold crypto.asymmetric.ed25519.field.add.fe_sub_loop.body
    split
    · rename_i hlt
      have hi10 : i.val < 10 := by scalar_tac
      step as ⟨x, hx⟩
      step as ⟨y, hy⟩
      have lx : x.val = limb a1 i.val := by simp [limb, hx, List.getD_eq_getElem?_getD, hi10]
      have ly : y.val = limb b1 i.val := by simp [limb, hy, List.getD_eq_getElem?_getD, hi10]
      have := hb i.val hi10
      step as ⟨z, hz⟩
      step as ⟨r1, hr1⟩
      step as ⟨i1, hi1⟩
      unfold Inv
      dsimp only
      refine ⟨⟨rfl, rfl, by omega, fun j hj => ?_⟩, by omega⟩
      rw [hr1, limb_set _ _ _ hi10]
      split
      · rename_i e; rw [e, hz, lx, ly]
      · exact hr j (by omega)
    · have e : i.val = 10 := by scalar_tac
      simp only [WP.spec_ok]
      rw [← e]; exact hr
  · exact hst

/-- `fe_add` never fails while each limb sum fits an i32, and adds limb by
    limb. -/
theorem fe_add_spec (a b : Fe)
    (hb : ∀ i < 10, I32.min ≤ limb a i + limb b i ∧ limb a i + limb b i ≤ I32.max) :
    crypto.asymmetric.ed25519.field.add.fe_add a b ⦃ r =>
      ∀ j < 10, limb r j = limb a j + limb b j ⦄ := by
  unfold crypto.asymmetric.ed25519.field.add.fe_add
  step with fe_add_loop_spec a b (a, b, _, 0#usize) ⟨rfl, rfl, by simp, fun j h => by simp at h⟩ hb
    as ⟨r, hr⟩
  exact hr

/-- `fe_sub` never fails while each limb difference fits an i32, and
    subtracts limb by limb. -/
theorem fe_sub_spec (a b : Fe)
    (hb : ∀ i < 10, I32.min ≤ limb a i - limb b i ∧ limb a i - limb b i ≤ I32.max) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b ⦃ r =>
      ∀ j < 10, limb r j = limb a j - limb b j ⦄ := by
  unfold crypto.asymmetric.ed25519.field.add.fe_sub
  step with fe_sub_loop_spec a b (a, b, _, 0#usize) ⟨rfl, rfl, by simp, fun j h => by simp at h⟩ hb
    as ⟨r, hr⟩
  exact hr

#print axioms fe_add_spec
#print axioms fe_sub_spec

end NonosExtraction.FieldAdd
