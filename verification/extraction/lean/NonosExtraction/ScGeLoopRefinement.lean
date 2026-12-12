/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The loop of `sc_ge` (src/crypto/asymmetric/ed25519/scalar/ops.rs), on the
extracted code: it ends with the borrow the model `borrow` computes over the
32 bytes (`sc_ge_loop_refines`).
-/

import NonosExtraction.ScGeBitsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_scalar_ops

set_option linter.hashCommand false

namespace NonosExtraction.ScGe

open Formal.Crypto.Ed25519Verify

theorem sc_ge_loop_refines (a b : Array Std.U8 32#usize)
    (st : core.ops.range.Range Std.Usize × Std.I32) (hst : Inv a b st) :
    crypto.asymmetric.ed25519.scalar.ops.sc_ge_loop st.1 a b st.2 ⦃ r =>
      r.val = (borrow (nums a) (nums b) 0 : Int) ⦄ := by
  unfold crypto.asymmetric.ed25519.scalar.ops.sc_ge_loop
  apply loop.spec_decr_nat (measure := fun y => 32 - y.1.start.val) (inv := Inv a b)
  · rintro ⟨it, bw⟩ ⟨he, hle, hb, hinv⟩
    dsimp only at he hle hb hinv
    unfold crypto.asymmetric.ed25519.scalar.ops.sc_ge_loop.body
    step as ⟨o, iter1, o_post1, o_post2⟩
    by_cases hlt : it.start.val < it.end.val
    · rw [if_pos hlt] at o_post1
      obtain ⟨ho, hs⟩ := o_post1
      simp only [ho]
      have hi : it.start.val < 32 := by omega
      have hia : it.start.val < a.val.length := by simp; omega
      have hib : it.start.val < b.val.length := by simp; omega
      have ha : (nums a).drop it.start.val =
          (a.val[it.start.val]'hia).val :: (nums a).drop (it.start.val + 1) := by
        have : it.start.val < (nums a).length := by simp [nums]; omega
        rw [List.drop_eq_getElem_cons this]; simp [nums]
      have hbb : (nums b).drop it.start.val =
          (b.val[it.start.val]'hib).val :: (nums b).drop (it.start.val + 1) := by
        have : it.start.val < (nums b).length := by simp [nums]; omega
        rw [List.drop_eq_getElem_cons this]; simp [nums]
      have hx := (a.val[it.start.val]'hia).hBounds
      have hy := (b.val[it.start.val]'hib).hBounds
      have hx8 : (a.val[it.start.val]'hia).val < 256 := by simpa using hx
      have hy8 : (b.val[it.start.val]'hib).val < 256 := by simpa using hy
      step as ⟨i1, i1_post⟩
      step as ⟨i2, i2_post⟩
      step as ⟨i3, i3_post⟩
      step as ⟨i4, i4_post⟩
      have v2 : i2.val = ((a.val[it.start.val]'hia).val : Int) := by
        rw [i2_post, hcast_val, i1_post]
      have v4 : i4.val = ((b.val[it.start.val]'hib).val : Int) := by
        rw [i4_post, hcast_val, i3_post]
      step as ⟨i5, i5_post⟩
      have hrange : I32.min ≤ i5.val - bw.val ∧ i5.val - bw.val ≤ I32.max := by
        rw [i5_post, v2, v4]; constructor <;> scalar_tac
      step as ⟨diff, diff_post⟩
      simp only [HShiftRight.hShiftRight, IScalar.shiftRight_IScalar, IScalar.shiftRight]
      rw [if_pos (by decide), if_pos (by decide)]
      have dv : diff.val = ((a.val[it.start.val]'hia).val : Int) -
          ((b.val[it.start.val]'hib).val : Int) - bw.val := by rw [diff_post, i5_post, v2, v4]
      have hd1 : -256 ≤ diff.bv.toInt := by
        change -256 ≤ diff.val; rcases hb with hb | hb <;> omega
      have hd2 : diff.bv.toInt ≤ 255 := by
        change diff.val ≤ 255; rcases hb with hb | hb <;> omega
      have hbit := sign_bit diff.bv hd1 hd2
      set nb : Std.I32 := ⟨diff.bv.sshiftRight (8#i32).toNat⟩ &&& 1#i32 with hnb
      have hv : nb.val = if diff.val < 0 then 1 else 0 := by
        have hc := BitVec.toInt_eq_toNat_cond nb.bv
        have e : nb.bv = diff.bv.sshiftRight 8 &&& 1#32 := rfl
        simp only [IScalar.val]
        rw [hc, e, hbit]
        split <;> simp
      simp only [bind_tc_ok, lift, WP.spec_ok]
      show Inv a b (iter1, nb) ∧ _
      refine ⟨⟨by rw [o_post2]; exact he, by dsimp only; omega, by rw [hv]; split <;> simp, ?_⟩, by omega⟩
      dsimp only
      rw [← hinv, ha, hbb, hs, hv]
      simp only [borrow]
      have hbn : ((bw.val.toNat : Nat) : Int) = bw.val := by rcases hb with hb | hb <;> simp [hb]
      rw [hbn, ← dv]
      split <;> rfl
    · rw [if_neg hlt] at o_post1
      obtain ⟨ho, _⟩ := o_post1
      simp only [ho, WP.spec_ok]
      have e : it.start.val = 32 := by omega
      rw [e] at hinv
      have da : (nums a).drop 32 = [] := by simp [nums]
      have db : (nums b).drop 32 = [] := by simp [nums]
      rw [da, db] at hinv
      simp only [borrow] at hinv
      rcases hb with hb | hb <;> rw [hb] at hinv ⊢ <;> simp at hinv <;> omega
  · exact hst

#print axioms sc_ge_loop_refines

end NonosExtraction.ScGe
