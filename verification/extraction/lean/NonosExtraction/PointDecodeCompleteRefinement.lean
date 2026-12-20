/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The kernel Ed25519 decoder accepts every canonical encoding of a curve
point (F-11, NKA-2026-169), on the extracted code of
src/crypto/asymmetric/ed25519/point/pack.rs.

`ge_unpack_complete`: if the 255-bit y the bytes encode is below p and
some x satisfies -x^2 + y^2 = 1 + d x^2 y^2 mod p, then `ge_unpack`
returns a point, unless x = 0 and the sign bit is set. With
`ge_unpack_spec` this pins the decoder: it accepts exactly the canonical
encodings of curve points.

The candidate root x = u v^3 (u v^7)^((p-5)/8) gives v x^2 = u t with
t = (x0 v^4)^((p-1)/2) for any root x0, and t^2 = 1 by Fermat in the
prime field, so v x^2 is u or -u and the second case is fixed by
sqrt(-1) (`root_cases`). A zero candidate forces x0 = 0 because d is not
-1 (`zero_root`).
-/
import NonosExtraction.PointDecodeRefinement
import NonosExtraction.FieldPrime
import Mathlib.FieldTheory.Finite.Basic

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointDecodeComplete

open nonos_m_crypto_asymmetric_ed25519_point_pack
open NonosExtraction.FieldTobytes (leval P feV Limbs)
open NonosExtraction.FieldMul (Tight Fit)
open NonosExtraction.PointDecode

abbrev F := ZMod (2 ^ 255 - 19)

instance : Fact (Nat.Prime (2 ^ 255 - 19)) := ⟨FieldPrime.prime_p⟩

theorem root_cases (u v X : F) (hc : u = X ^ 2 * v) :
    v * (u * v ^ 3 * (u * v ^ 7) ^ (2 ^ 252 - 3)) ^ 2 = u ∨
      v * (u * v ^ 3 * (u * v ^ 7) ^ (2 ^ 252 - 3)) ^ 2 = -u := by
  by_cases hu : u = 0
  · left; simp [hu]
  have hX : X * v ^ 4 ≠ 0 := by
    intro h; apply hu; rcases mul_eq_zero.mp h with h | h
    · simp [hc, h]
    · simp [hc, pow_eq_zero_iff (by norm_num : 4 ≠ 0) |>.mp h]
  have ht : ((X * v ^ 4) ^ (2 ^ 254 - 10)) ^ 2 = 1 := by
    rw [← pow_mul]; exact ZMod.pow_card_sub_one_eq_one hX
  have he : v * (u * v ^ 3 * (u * v ^ 7) ^ (2 ^ 252 - 3)) ^ 2 =
      u * (X * v ^ 4) ^ (2 ^ 254 - 10) := by
    subst hc; ring
  rw [he, sq] at *
  rcases mul_self_eq_one_iff.mp ht with h | h
  · left; rw [h, mul_one]
  · right; rw [h, mul_neg_one]

theorem zero_root (U V X Y d c : F) (hU : U = Y ^ 2 - 1) (hV : V = d * Y ^ 2 + 1) (hd : d ≠ -1)
    (hc : U = X ^ 2 * V) (hr : V * c ^ 2 = U) (h0 : c = 0) : X = 0 := by
  subst h0
  have hu : U = 0 := by rw [← hr]; ring
  rcases mul_eq_zero.mp (hc ▸ hu : X ^ 2 * V = 0) with h | h
  · exact pow_eq_zero_iff (by norm_num) |>.mp h
  · exfalso; apply hd
    have hy : Y ^ 2 = 1 := by linear_combination hu.symm.trans hU |>.symm
    linear_combination (hV.symm.trans h) - d * hy

theorem D_ne : (feV crypto.asymmetric.ed25519.point.types.D : F) ≠ -1 := by
  intro h
  have := (PointDecode.toZ _ 0).mp (by rw [D_value]; rfl)
  push_cast at this
  rw [h] at this
  exact absurd (by linear_combination -this : (1 : F) = 0) one_ne_zero

theorem sqrtm1_sq : (feV (Array.make 10#usize [
    (-32595792)#i32, (-7943725)#i32, 9377950#i32, 3500415#i32,
    12389472#i32, (-272473)#i32, (-25146209)#i32, (-2005654)#i32,
    326686#i32, 11406482#i32]) : F) ^ 2 = -1 := by
  have h : (feV (Array.make 10#usize [
      (-32595792)#i32, (-7943725)#i32, 9377950#i32, 3500415#i32,
      12389472#i32, (-272473)#i32, (-25146209)#i32, (-2005654)#i32,
      326686#i32, 11406482#i32]) ^ 2) % P = (-1) % P := by
    simp [feV, Array.make]; unfold P; norm_num
  have := (PointDecode.toZ _ _).mp h; push_cast at this; exact this

theorem tail_some (s : Array Std.U8 32#usize) (c y f : Fe) (hc : Tight c) (hy : Fit y)
    (hz : (s.val[31]!).val / 128 = 1 → feV c % P ≠ 0) :
    (do
      let i ← Array.index_usize s 31#usize
      let i1 ← i >>> 7#i32
      let sign ← lift (i1 &&& 1#u8)
      if sign = 1#u8 then do
          let f4 ← crypto.asymmetric.ed25519.field.types.Fe.zero
          let b2 ← crypto.asymmetric.ed25519.field.compare.fe_equal c f4
          if b2 then ok none
            else do
              let b3 ← crypto.asymmetric.ed25519.field.compare.fe_is_odd c
              let i2 ← lift (UScalar.cast_fromBool .U8 b3)
              let x1 ← if i2 != sign then crypto.asymmetric.ed25519.field.add.fe_sub f4 c else ok c
              let f5 ← crypto.asymmetric.ed25519.field.arithmetic.fe_mul x1 y
              ok (some ({ x := x1, y := y, z := f, t := f5 } : crypto.asymmetric.ed25519.point.types.GeP3))
        else do
          let b2 ← crypto.asymmetric.ed25519.field.compare.fe_is_odd c
          let i2 ← lift (UScalar.cast_fromBool .U8 b2)
          let x1 ←
            if i2 != sign then do
                let f4 ← crypto.asymmetric.ed25519.field.types.Fe.zero
                crypto.asymmetric.ed25519.field.add.fe_sub f4 c
              else ok c
          let f4 ← crypto.asymmetric.ed25519.field.arithmetic.fe_mul x1 y
          ok (some ({ x := x1, y := y, z := f, t := f4 } : crypto.asymmetric.ed25519.point.types.GeP3)))
      ⦃ r => r ≠ none ⦄ := by
  have hcf := tight_fit hc
  have hcl := fit_limbs hcf
  have h31 : (s.val[31]!).val < 256 := by scalar_tac
  step
  step
  step
  have hsv : sign.val = (s.val[31]!).val / 128 := by
    rw [sign_post1]; simp [i1_post1, i_post, Nat.shiftRight_eq_div_pow, Nat.and_one_is_mod]
    scalar_tac
  split
  · step
    step
    split
    · rename_i hs hb2
      have hs' : sign.val = 1 := by rw [hs]; rfl
      exact absurd (by rw [b2_post.mp hb2, f4_post1]; rfl) (hz (by omega))
    · step
      step
      split
      · step
        step
        simp
      · step
        simp
  · step
    step
    split
    · step
      step
      step
      simp
    · step
      simp

theorem cz {a b : Int} (h : a % P = b % P) : (a : F) = b := (PointDecode.toZ a b).mp h

theorem zero_cz {a : Int} (h : a % P = 0) : (a : F) = 0 := by
  have := cz (b := 0) (by rw [h]; rfl); simpa using this

/-- `ge_unpack` returns a point for every encoding of a curve point whose
    y is below p, except x = 0 with the sign bit set. -/
theorem ge_unpack_complete (s : Array Std.U8 32#usize) (X : Int) (hy : leval s.val % 2 ^ 255 < P)
    (hc : (leval s.val % 2 ^ 255 * (leval s.val % 2 ^ 255) - X * X) % P =
      (1 + feV crypto.asymmetric.ed25519.point.types.D * (X * X) *
        (leval s.val % 2 ^ 255 * (leval s.val % 2 ^ 255))) % P)
    (hs : X % P = 0 → (s.val[31]!).val / 128 = 0) :
    crypto.asymmetric.ed25519.point.pack.ge_unpack s ⦃ r => r ≠ none ⦄ := by
  have hD := D_fit
  have hS := sqrtm1_fit
  unfold crypto.asymmetric.ed25519.point.pack.ge_unpack
  rw [PointUnpack.below_p_same]
  step with PointCanon.below_p_spec s as ⟨b, hb⟩
  have hbt : b = true := hb.mpr (by
    rw [leval_le] at hy; simp only [PointCanon.nums, PointCanon.P]; unfold P at hy; omega)
  rw [if_pos hbt]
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
  step
  step
  step
  step
  step
  step
  generalize hYi : leval s.val % 2 ^ 255 = Yi at hc y_post1
  have cy : (feV y : F) = (Yi : F) := cz y_post1
  have cc := cz hc
  push_cast at cc
  have cy2 := cz y2_post1
  have cf1 := cz f1_post1
  have cv2 := cz v2_post1
  have cv3 := cz v3_post1
  have cv4 := cz v4_post1
  have cv7 := cz v7_post1
  have cuv3 := cz uv3_post1
  have cuv7 := cz uv7_post1
  have cf2 := cz f2_post1
  have cx := cz x_post1
  have cf3 := cz f3_post1
  have cx2v := cz x2v_post1
  have cu := congrArg (fun z : Int => (z : F)) u_post1
  have cv := congrArg (fun z : Int => (z : F)) v_post1
  push_cast [f_post1] at cy2 cf1 cv2 cv3 cv4 cv7 cuv3 cuv7 cf2 cx cf3 cx2v cu cv
  set Y : F := (Yi : F)
  set U : F := (feV u : F)
  set V : F := (feV v : F)
  have hU : U = Y ^ 2 - 1 := by rw [cu, cy2, cy]; ring
  have hV : V = (feV crypto.asymmetric.ed25519.point.types.D : F) * Y ^ 2 + 1 := by
    rw [cv, cf1, cy2, cy]; ring
  have hcur : U = (X : F) ^ 2 * V := by rw [hU, hV]; linear_combination cc
  have hxf : (feV x : F) = U * V ^ 3 * (U * V ^ 7) ^ (2 ^ 252 - 3) := by
    rw [cx, cuv3, cf2, cuv7, cv7, cv3, cv4, cv2]; ring
  have hx2v : (feV x2v : F) = V * (feV x : F) ^ 2 := by rw [cx2v, cf3]; ring
  have hroot := root_cases U V X hcur
  rw [← hxf] at hroot
  have hz : ∀ c : Fe, V * (feV c : F) ^ 2 = U →
      (s.val[31]!).val / 128 = 1 → feV c % P ≠ 0 :=
    fun c hr h1 h0 => by
      have hX0 := zero_root U V X Y _ _ hU hV D_ne hcur hr (zero_cz h0)
      have := hs (by have := (PointDecode.toZ X 0).mpr (by simpa using hX0); simpa using this)
      omega
  split
  · rename_i hb1
    have hr : V * (feV x : F) ^ 2 = U := by rw [← hx2v]; exact cz (b1_post.mp hb1)
    exact tail_some s x y f x_post2 y_post3 (hz x hr)
  · rename_i hb1
    have hr : V * (feV x : F) ^ 2 = -U := hroot.resolve_left fun h =>
      hb1 (b1_post.mpr ((PointDecode.toZ _ _).mpr (by rw [hx2v, h])))
    step
    step
    step
    step
    have cx1 := cz x1_post1
    have cf4 := cz f4_post1
    have cx2v1 := cz x2v1_post1
    push_cast at cx1 cf4 cx2v1
    have hr1 : V * (feV x1 : F) ^ 2 = U := by
      have hi := sqrtm1_sq
      rw [cx1, mul_pow, hi]; linear_combination -hr
    have hb2 : b2 = true := b2_post.mpr ((PointDecode.toZ _ _).mpr (by
      rw [cx2v1, cf4]; change (feV x1 : F) * feV x1 * V = U; linear_combination hr1))
    rw [if_pos hb2]
    exact tail_some s x1 y f x1_post2 y_post3 (hz x1 hr1)

#print axioms root_cases
#print axioms ge_unpack_complete

end NonosExtraction.PointDecodeComplete
