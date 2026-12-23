/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

Both Ed25519 scalar ladders compute [k]P (F-11), on the extracted code of
src/crypto/asymmetric/ed25519/point/scalarmult.rs. `Rep p Q` says the extended
point `p` has nonzero Z, stands for the affine point `Q` and keeps limbs within
2^25. One addition round and one doubling round take representatives to
representatives of the sum in `EdwardsGroup`, using the complete addition law
for a nonzero Z. The loop keeps result at [k mod 2^i]P and temp at [2^i]P, so
after 256 rounds result is [k]P for the little-endian k of the scalar bytes.
The constant-time ladder always adds and keeps the sum through `ge_cmov`,
which returns exactly one of its two points as the mask says.
Three doublings give [8]P, so `ge_has_large_order` says no exactly when [8]P
is the identity: the points of small order.
`ge_basepoint` decodes to the point B with y = 4/5 and x even, so the
constant-time base ladder gives [k]B.
-/
import NonosExtraction.PointLadderRefinement
import NonosExtraction.EdwardsGroup

open Aeneas Aeneas.Std Result

namespace NonosExtraction.PointLadderValue

open nonos_m_crypto_asymmetric_ed25519_point_scalarmult
open NonosExtraction.FieldTobytes (P feV)
open NonosExtraction.PointDecode (Fe)
open NonosExtraction.PointAdd (Bd bd_mono)
open NonosExtraction.PointLadder (GeP3 Ok3)
open NonosExtraction.PointDecodeComplete (F cz)
open NonosExtraction.EdwardsGroup (OnCurve)

set_option maxRecDepth 100000 in
theorem mul_v (a b : Fe) (ha : Bd (3 * 2 ^ 25) a) (hb : Bd (3 * 2 ^ 25) b) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r =>
      (feV r : F) = feV a * feV b ∧ Bd (2 ^ 25) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b := rfl
  rw [e]
  exact WP.spec_mono (PointAdd.mul_bd a b ha hb) fun _ h =>
    ⟨by have := cz h.1; push_cast at this; exact this, h.2⟩

theorem add_v (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_add a b ⦃ r =>
      (feV r : F) = feV a + feV b ∧ Bd (A + B) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.add.fe_add a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.add.fe_add a b := rfl
  rw [e]
  exact WP.spec_mono (PointAdd.add_bd a b A B ha hb hAB) fun _ h => ⟨by rw [h.1]; push_cast; rfl, h.2⟩

theorem sub_v (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b ⦃ r =>
      (feV r : F) = feV a - feV b ∧ Bd (A + B) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.add.fe_sub a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.add.fe_sub a b := rfl
  rw [e]
  exact WP.spec_mono (PointAdd.sub_bd a b A B ha hb hAB) fun _ h => ⟨by rw [h.1]; push_cast; rfl, h.2⟩

theorem D2_eq : (feV crypto.asymmetric.ed25519.point.types.D2 : F) =
    2 * (feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D : F) := by
  have h2 : (feV crypto.asymmetric.ed25519.point.types.D2 * 121666 + 2 * 121665) % P = 0 := by
    unfold crypto.asymmetric.ed25519.point.types.D2; simp [feV, Array.make]; unfold P; norm_num
  have c2 := cz (b := 0) (by rw [h2]; rfl)
  have c1 := cz (b := 0) (by rw [PointDecode.D_value]; rfl)
  push_cast at c1 c2
  have h6 : ((121666 : ℕ) : F) ≠ ((0 : ℕ) : F) := fun e =>
    absurd ((ZMod.natCast_eq_natCast_iff' _ _ _).mp e) (by decide +kernel)
  push_cast at h6
  exact mul_right_cancel₀ h6 (by linear_combination c2 - 2 * c1)

local notation "dD" =>
  (feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D : F)

/-- `p` in extended coordinates stands for the affine point `Q`. -/
def Rep (p : GeP3) (Q : F × F) : Prop :=
  Ok3 p ∧ (feV p.z : F) ≠ 0 ∧ (feV p.x : F) = Q.1 * feV p.z ∧ (feV p.y : F) = Q.2 * feV p.z ∧
    (feV p.t : F) * feV p.z = feV p.x * feV p.y

theorem t_eq {p : GeP3} {Q : F × F} (h : Rep p Q) : (feV p.t : F) = Q.1 * Q.2 * feV p.z := by
  obtain ⟨-, hz, hx, hy, ht⟩ := h
  exact mul_right_cancel₀ hz (by rw [ht, hx, hy]; ring)

theorem add_round (p q : GeP3) (P1 P2 : F × F) (hp : Rep p P1) (hq : Rep q P2)
    (h1 : OnCurve dD P1) (h2 : OnCurve dD P2) :
    (do
      let c ← crypto.asymmetric.ed25519.point.ops.ge_to_cached q
      let r ← crypto.asymmetric.ed25519.point.ops.ge_add p c
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) ⦃ s => Rep s (EdwardsGroup.add dD P1 P2) ⦄ := by
  have ht1 := t_eq hp
  have ht2 := t_eq hq
  obtain ⟨⟨hpx, hpy, hpz, hpt⟩, hz1, hx1, hy1, -⟩ := hp
  obtain ⟨⟨hqx, hqy, hqz, hqt⟩, hz2, hx2, hy2, -⟩ := hq
  obtain ⟨x1, y1⟩ := P1
  obtain ⟨x2, y2⟩ := P2
  obtain ⟨hD, hE⟩ := EdwardsGroup.den EdwardsGroup.D_not_square PointDecodeComplete.sqrtm1_sq
    x1 y1 x2 y2 h1 h2
  dsimp only at *
  have hD2 := PointLadder.D2_b
  unfold crypto.asymmetric.ed25519.point.ops.ge_to_cached crypto.asymmetric.ed25519.field.types.fe_copy
    crypto.asymmetric.ed25519.point.ops.ge_add crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3
  step with add_v q.y q.x _ _ hqy hqx (by norm_num) as ⟨a, ha, ba⟩
  step with sub_v q.y q.x _ _ hqy hqx (by norm_num) as ⟨b, hb, bb⟩
  step with mul_v q.t _ (bd_mono hqt (by norm_num)) hD2 as ⟨t2d, ht2d, bt2d⟩
  step with add_v p.y p.x _ _ hpy hpx (by norm_num) as ⟨ypx, hypx, bypx⟩
  step with sub_v p.y p.x _ _ hpy hpx (by norm_num) as ⟨ymx, hymx, bymx⟩
  step with mul_v ypx a (bd_mono bypx (by norm_num)) (bd_mono ba (by norm_num)) as ⟨pp, hpp, bpp⟩
  step with mul_v ymx b (bd_mono bymx (by norm_num)) (bd_mono bb (by norm_num)) as ⟨mm, hmm, bmm⟩
  step with mul_v p.t t2d (bd_mono hpt (by norm_num)) (bd_mono bt2d (by norm_num)) as ⟨tt, htt, btt⟩
  step with mul_v p.z q.z (bd_mono hpz (by norm_num)) (bd_mono hqz (by norm_num)) as ⟨zz, hzz, bzz⟩
  step with add_v zz zz _ _ bzz bzz (by norm_num) as ⟨zz2, hzz2, bzz2⟩
  step with sub_v pp mm _ _ bpp bmm (by norm_num) as ⟨e, he, be⟩
  step with add_v pp mm _ _ bpp bmm (by norm_num) as ⟨h, hh, bh⟩
  step with add_v zz2 tt _ _ bzz2 btt (by norm_num) as ⟨g, hg, bg⟩
  step with sub_v zz2 tt _ _ bzz2 btt (by norm_num) as ⟨f, hf, bf⟩
  step with mul_v e f (bd_mono be (by norm_num)) (bd_mono bf (by norm_num)) as ⟨x3, hx3, bx3⟩
  step with mul_v h g (bd_mono bh (by norm_num)) (bd_mono bg (by norm_num)) as ⟨y3, hy3, by3⟩
  step with mul_v g f (bd_mono bg (by norm_num)) (bd_mono bf (by norm_num)) as ⟨z3, hz3, bz3⟩
  step with mul_v e h (bd_mono be (by norm_num)) (bd_mono bh (by norm_num)) as ⟨t3, ht3, bt3⟩
  have eE : (feV e : F) = 2 * feV p.z * feV q.z * (x1 * y2 + y1 * x2) := by
    rw [he, hpp, hmm, hypx, ha, hymx, hb, hx1, hy1, hx2, hy2]; ring
  have eH : (feV h : F) = 2 * feV p.z * feV q.z * (y1 * y2 + x1 * x2) := by
    rw [hh, hpp, hmm, hypx, ha, hymx, hb, hx1, hy1, hx2, hy2]; ring
  have eG : (feV g : F) = 2 * feV p.z * feV q.z * (1 + dD * x1 * x2 * y1 * y2) := by
    rw [hg, hzz2, hzz, htt, ht2d, ht1, ht2, D2_eq]; ring
  have eF : (feV f : F) = 2 * feV p.z * feV q.z * (1 - dD * x1 * x2 * y1 * y2) := by
    rw [hf, hzz2, hzz, htt, ht2d, ht1, ht2, D2_eq]; ring
  have two : (2 : F) ≠ 0 := by
    have : ((2 : ℕ) : F) ≠ ((0 : ℕ) : F) := fun h =>
      absurd ((ZMod.natCast_eq_natCast_iff' _ _ _).mp h) (by decide +kernel)
    simpa using this
  have hz3' : (feV z3 : F) ≠ 0 := by
    rw [hz3, eG, eF]
    exact mul_ne_zero (mul_ne_zero (mul_ne_zero (mul_ne_zero two hz1) hz2) hD)
      (mul_ne_zero (mul_ne_zero (mul_ne_zero two hz1) hz2) hE)
  refine ⟨⟨bx3, by3, bz3, bt3⟩, hz3', ?_, ?_, ?_⟩ <;> simp only [EdwardsGroup.add]
  · rw [hx3, hz3, eE, eF, eG, div_mul_eq_mul_div, eq_div_iff hD]; ring
  · rw [hy3, hz3, eH, eF, eG, div_mul_eq_mul_div, eq_div_iff hE]; ring
  · rw [ht3, hz3, hx3, hy3]; ring

theorem double_round (p : GeP3) (Q : F × F) (hp : Rep p Q) (hQ : OnCurve dD Q) :
    (do
      let g ← crypto.asymmetric.ed25519.point.types.GeP3.to_p2 p
      let r ← crypto.asymmetric.ed25519.point.ops.ge_double g
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) ⦃ s => Rep s (EdwardsGroup.add dD Q Q) ⦄ := by
  obtain ⟨⟨hpx, hpy, hpz, -⟩, hz, hx, hy, -⟩ := hp
  obtain ⟨x, y⟩ := Q
  obtain ⟨hD, hE⟩ := EdwardsGroup.den EdwardsGroup.D_not_square PointDecodeComplete.sqrtm1_sq
    x y x y hQ hQ
  simp only [OnCurve] at hQ
  dsimp only at *
  simp only [crypto.asymmetric.ed25519.point.types.GeP3.to_p2, bind_tc_ok]
  unfold crypto.asymmetric.ed25519.point.ops.ge_double crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq
  dsimp only
  step with mul_v p.x p.x (bd_mono hpx (by norm_num)) (bd_mono hpx (by norm_num)) as ⟨xx, hxx, bxx⟩
  step with mul_v p.y p.y (bd_mono hpy (by norm_num)) (bd_mono hpy (by norm_num)) as ⟨yy, hyy, byy⟩
  step with add_v p.z p.z _ _ hpz hpz (by norm_num) as ⟨z2, hz2, bz2⟩
  step with mul_v z2 p.z (bd_mono bz2 (by norm_num)) (bd_mono hpz (by norm_num)) as ⟨zz2, hzz2, bzz2⟩
  step with add_v p.x p.y _ _ hpx hpy (by norm_num) as ⟨xpy, hxpy, bxpy⟩
  step with mul_v xpy xpy (bd_mono bxpy (by norm_num)) (bd_mono bxpy (by norm_num)) as ⟨xpy2, hxpy2, bxpy2⟩
  step with add_v yy xx _ _ byy bxx (by norm_num) as ⟨ypx, hypx, bypx⟩
  step with sub_v yy xx _ _ byy bxx (by norm_num) as ⟨ymx, hymx, bymx⟩
  step with sub_v xpy2 ypx _ _ bxpy2 bypx (by norm_num) as ⟨e, he, be⟩
  step with sub_v zz2 ymx _ _ bzz2 bymx (by norm_num) as ⟨f, hf, bf⟩
  step with mul_v e f (bd_mono be (by norm_num)) (bd_mono bf (by norm_num)) as ⟨x3, hx3, bx3⟩
  step with mul_v ypx ymx (bd_mono bypx (by norm_num)) (bd_mono bymx (by norm_num)) as ⟨y3, hy3, by3⟩
  step with mul_v ymx f (bd_mono bymx (by norm_num)) (bd_mono bf (by norm_num)) as ⟨z3, hz3, bz3⟩
  step with mul_v e ypx (bd_mono be (by norm_num)) (bd_mono bypx (by norm_num)) as ⟨t3, ht3, bt3⟩
  have eM : (feV ymx : F) = (feV p.z : F) ^ 2 * (1 + dD * x * x * y * y) := by
    rw [hymx, hyy, hxx, hx, hy]; linear_combination (feV p.z : F) ^ 2 * hQ
  have eF : (feV f : F) = (feV p.z : F) ^ 2 * (1 - dD * x * x * y * y) := by
    rw [hf, hzz2, hz2, eM]; ring
  have eE : (feV e : F) = (feV p.z : F) ^ 2 * (x * y + y * x) := by
    rw [he, hxpy2, hxpy, hypx, hyy, hxx, hx, hy]; ring
  have eP : (feV ypx : F) = (feV p.z : F) ^ 2 * (y * y + x * x) := by
    rw [hypx, hyy, hxx, hx, hy]; ring
  have hz3' : (feV z3 : F) ≠ 0 := by
    rw [hz3, eM, eF]
    exact mul_ne_zero (mul_ne_zero (pow_ne_zero 2 hz) hD) (mul_ne_zero (pow_ne_zero 2 hz) hE)
  refine ⟨⟨bx3, by3, bz3, bt3⟩, hz3', ?_, ?_, ?_⟩ <;> simp only [EdwardsGroup.add]
  · rw [hx3, hz3, eE, eF, eM, div_mul_eq_mul_div, eq_div_iff hD]; ring
  · rw [hy3, hz3, eP, eF, eM, div_mul_eq_mul_div, eq_div_iff hE]; ring
  · rw [ht3, hz3, hx3, hy3]; ring

theorem arr_eq {r s : Array Std.I32 10#usize} (h : ∀ j < 10, r.val[j]! = s.val[j]!) : r = s := by
  apply Subtype.ext
  apply List.ext_getElem (by simp [r.property, s.property]) fun j h1 h2 => ?_
  have := h j (by simpa [r.property] using h1)
  rwa [getElem!_pos r.val j h1, getElem!_pos s.val j h2] at this

theorem cmov_eq (a b : Fe) (mask : Std.U8) :
    crypto.asymmetric.ed25519.field.compare.fe_cmov a b mask ⦃ r =>
      r = if mask = 255#u8 then b else a ⦄ := by
  unfold crypto.asymmetric.ed25519.field.compare.fe_cmov
  split
  · rename_i hm
    step with PointLadder.cmov_loop_spec a b b _ (Array.repeat 10#usize 0#i32) 0#usize
      (Or.inl ⟨rfl, rfl⟩) (by simp) (by simp) as ⟨r, hr⟩
    exact arr_eq hr
  · rename_i hm
    step with PointLadder.cmov_loop_spec a b a _ (Array.repeat 10#usize 0#i32) 0#usize
      (Or.inr ⟨rfl, rfl⟩) (by simp) (by simp) as ⟨r, hr⟩
    exact arr_eq hr

theorem ge_cmov_eq (a b : GeP3) (mask : Std.U8) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_cmov a b mask ⦃ r =>
      r = if mask = 255#u8 then b else a ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_cmov
  step with cmov_eq a.x b.x mask as ⟨x, hx⟩
  step with cmov_eq a.y b.y mask as ⟨y, hy⟩
  step with cmov_eq a.z b.z mask as ⟨z, hz⟩
  step with cmov_eq a.t b.t mask as ⟨t, ht⟩
  by_cases hm : mask = 255#u8 <;> simp only [hm, ↓reduceIte] at hx hy hz ht ⊢ <;> subst hx hy hz ht <;> rfl

theorem add_then {α : Type} (p q : GeP3) (P1 P2 : F × F) (hp : Rep p P1) (hq : Rep q P2)
    (h1 : OnCurve dD P1) (h2 : OnCurve dD P2)
    (k : GeP3 → Result α) (post : α → Prop) (hk : ∀ s, Rep s (EdwardsGroup.add dD P1 P2) → k s ⦃ post ⦄) :
    (do
      let c ← crypto.asymmetric.ed25519.point.ops.ge_to_cached q
      let r ← crypto.asymmetric.ed25519.point.ops.ge_add p c
      let s ← crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r
      k s) ⦃ post ⦄ := by
  have h : (Bind.bind (do
      let c ← crypto.asymmetric.ed25519.point.ops.ge_to_cached q
      let r ← crypto.asymmetric.ed25519.point.ops.ge_add p c
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) k) ⦃ post ⦄ :=
    WP.spec_bind (add_round p q P1 P2 hp hq h1 h2) hk
  simpa only [bind_assoc_eq] using h

theorem double_then {α : Type} (p : GeP3) (Q : F × F) (hp : Rep p Q) (hQ : OnCurve dD Q)
    (k : GeP3 → Result α) (post : α → Prop) (hk : ∀ s, Rep s (EdwardsGroup.add dD Q Q) → k s ⦃ post ⦄) :
    (do
      let g ← crypto.asymmetric.ed25519.point.types.GeP3.to_p2 p
      let r ← crypto.asymmetric.ed25519.point.ops.ge_double g
      let s ← crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r
      k s) ⦃ post ⦄ := by
  have h : (Bind.bind (do
      let g ← crypto.asymmetric.ed25519.point.types.GeP3.to_p2 p
      let r ← crypto.asymmetric.ed25519.point.ops.ge_double g
      crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r) k) ⦃ post ⦄ :=
    WP.spec_bind (double_round p Q hp hQ) hk
  simpa only [bind_assoc_eq] using h

theorem identity_rep : crypto.asymmetric.ed25519.point.ops.ge_identity ⦃ r => Rep r (0, 1) ⦄ := by
  have h := PointLadder.identity_spec
  have e : crypto.asymmetric.ed25519.point.ops.ge_identity = ok
      { x := Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32],
        y := Array.make 10#usize [1#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32],
        z := Array.make 10#usize [1#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32],
        t := Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32] } := rfl
  rw [e] at h ⊢
  simp only [WP.spec_ok] at h ⊢
  refine ⟨h, ?_, ?_, ?_, ?_⟩ <;> simp [feV, Array.make]

theorem le_bit : ∀ (l : List Nat), (∀ x ∈ l, x < 256) → ∀ i,
    Formal.Crypto.Ed25519Verify.le l / 2 ^ i % 2 = l.getD (i / 8) 0 / 2 ^ (i % 8) % 2
  | [], _, i => by simp [Formal.Crypto.Ed25519Verify.le]
  | x :: xs, hb, i => by
    have hx : x < 256 := hb x (by simp)
    simp only [Formal.Crypto.Ed25519Verify.le]
    by_cases hi : i < 8
    · have e : x + 256 * Formal.Crypto.Ed25519Verify.le xs =
          x + 2 ^ i * (2 * (2 ^ (7 - i) * Formal.Crypto.Ed25519Verify.le xs)) := by
        interval_cases i <;> ring
      rw [e, Nat.add_mul_div_left _ _ (by positivity), Nat.add_mul_mod_self_left,
        Nat.div_eq_of_lt hi, Nat.mod_eq_of_lt hi, List.getD_cons_zero]
    · have e1 : 2 ^ i = 256 * 2 ^ (i - 8) := by
        rw [show (256 : ℕ) = 2 ^ 8 by norm_num, ← pow_add]; congr 1; omega
      rw [e1, ← Nat.div_div_eq_div_mul, Nat.add_mul_div_left _ _ (by norm_num), Nat.div_eq_of_lt hx,
        zero_add, le_bit xs (fun y hy => hb y (by simp [hy])) (i - 8)]
      have h8 : i / 8 = (i - 8) / 8 + 1 := by omega
      rw [h8, List.getD_cons_succ, show i % 8 = (i - 8) % 8 by omega]

/-- The 256-bit little-endian value of the scalar bytes. -/
def kN (s : Array Std.U8 32#usize) : ℕ := Formal.Crypto.Ed25519Verify.le (s.val.map (·.val))

theorem le_lt : ∀ l : List Nat, (∀ x ∈ l, x < 256) →
    Formal.Crypto.Ed25519Verify.le l < 256 ^ l.length
  | [], _ => by simp [Formal.Crypto.Ed25519Verify.le]
  | x :: xs, hb => by
    have := le_lt xs (fun y hy => hb y (by simp [hy]))
    have := hb x (by simp)
    simp only [Formal.Crypto.Ed25519Verify.le, List.length_cons, pow_succ]
    nlinarith

theorem kN_lt (s : Array Std.U8 32#usize) : kN s < 2 ^ 256 := by
  have := le_lt (s.val.map (·.val)) (fun x hx => by
    simp only [List.mem_map] at hx; obtain ⟨y, _, rfl⟩ := hx; simpa using y.hBounds)
  simpa [kN, show (2 : ℕ) ^ 256 = 256 ^ 32 by norm_num] using this

theorem kN_bit (s : Array Std.U8 32#usize) (i : ℕ) (hi : i < 256) :
    kN s / 2 ^ i % 2 = (s.val[i / 8]!).val / 2 ^ (i % 8) % 2 := by
  rw [kN, le_bit _ (fun x hx => by
    simp only [List.mem_map] at hx; obtain ⟨y, _, rfl⟩ := hx; simpa using y.hBounds)]
  have : i / 8 < s.val.length := by simp; omega
  simp [List.getD_eq_getElem?_getD, List.getElem?_eq_getElem this]

open EdwardsGroup in
theorem vartime_loop_value (scalar : Array Std.U8 32#usize) (iter : core.ops.range.Range Std.Usize)
    (result temp : GeP3) (P0 : Point) (hend : iter.end.val = 256) (hs : iter.start.val ≤ 256)
    (hr : Rep result ((kN scalar % 2 ^ iter.start.val) • P0).1)
    (ht : Rep temp ((2 ^ iter.start.val) • P0).1) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop iter scalar result temp
      ⦃ r => Rep r (kN scalar • P0).1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop
  apply loop.spec_decr_nat
    (measure := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) => 256 - st.1.start.val)
    (inv := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) =>
      st.1.end.val = 256 ∧ st.1.start.val ≤ 256 ∧
        Rep st.2.1 ((kN scalar % 2 ^ st.1.start.val) • P0).1 ∧ Rep st.2.2 ((2 ^ st.1.start.val) • P0).1)
  · rintro ⟨it, res, tmp⟩ ⟨he, hle, hres, htmp⟩
    unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop.body
    step as ⟨o, it1, ho, hend1⟩
    simp only at he hle hres htmp
    split
    · simp only [WP.spec_ok]
      by_cases hlt : it.start.val < it.end.val
      · rw [if_pos hlt] at ho; cases ho.1
      · have h256 : it.start.val = 256 := by omega
        rw [h256, Nat.mod_eq_of_lt (kN_lt scalar)] at hres
        exact hres
    · rename_i i
      by_cases hlt : it.start.val < it.end.val
      · rw [if_pos hlt] at ho
        obtain ⟨hsome, hstart⟩ := ho
        cases hsome
        step
        step
        step
        step
        step
        have hb : bit.val = kN scalar / 2 ^ it.start.val % 2 := by
          rw [kN_bit scalar _ (by omega), bit_post1, ← byte_idx_post, ← bit_idx_post]
          have hbl : byte_idx.val < scalar.val.length := by simp; omega
          simp [i2_post1, i1_post, Nat.shiftRight_eq_div_pow, Nat.and_one_is_mod,
            List.getElem?_eq_getElem hbl]
        have htmp' : (2 ^ (it.start.val + 1)) • P0 = 2 ^ it.start.val • P0 + 2 ^ it.start.val • P0 := by
          rw [pow_succ, mul_two, add_nsmul]
        split
        · rename_i h1
          have hb1 : kN scalar / 2 ^ it.start.val % 2 = 1 := by rw [← hb, h1]; rfl
          simp only [bind_assoc_eq]
          refine add_then res tmp _ _ hres htmp (Subtype.property _) (Subtype.property _) _ _
            fun res1 hres1 => ?_
          refine double_then tmp _ htmp (Subtype.property _) _ _ fun tmp1 htmp1 => ?_
          have e : (kN scalar % 2 ^ (it.start.val + 1)) • P0 =
              (kN scalar % 2 ^ it.start.val) • P0 + 2 ^ it.start.val • P0 := by
            rw [Nat.mod_pow_succ, hb1, mul_one, add_nsmul]
          simp only [WP.spec_ok]
          refine ⟨by rw [hend1]; exact he, by omega, ?_, ?_, by omega⟩
          · rw [hstart, e]; exact hres1
          · rw [hstart, htmp']; exact htmp1
        · rename_i h1
          have hb0 : kN scalar / 2 ^ it.start.val % 2 = 0 := by
            have : bit.val ≠ 1 := fun h => h1 (UScalar.eq_of_val_eq (by rw [h]; rfl))
            omega
          simp only [bind_tc_ok]
          refine double_then tmp _ htmp (Subtype.property _) _ _ fun tmp1 htmp1 => ?_
          simp only [WP.spec_ok]
          refine ⟨by rw [hend1]; exact he, by omega, ?_, ?_, by omega⟩
          · rw [hstart, Nat.mod_pow_succ, hb0, mul_zero, add_zero]; exact hres
          · rw [hstart, htmp']; exact htmp1
      · rw [if_neg hlt] at ho
        cases ho.1
  · exact ⟨hend, hs, hr, ht⟩

open EdwardsGroup in
/-- `ge_scalarmult_vartime` returns [k]P for the 256-bit little-endian k the
    scalar bytes encode. -/
theorem vartime_value (p : GeP3) (P0 : Point) (scalar : Array Std.U8 32#usize) (hp : Rep p P0.1) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime p scalar
      ⦃ r => Rep r (kN scalar • P0).1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime
  step with identity_rep as ⟨r0, hr0⟩
  exact vartime_loop_value scalar _ r0 p P0 rfl (by simp) (by convert hr0 using 1; show ((kN scalar % 2 ^ 0) • P0 : Point).1 = _; rw [pow_zero, Nat.mod_one, zero_smul]; rfl) (by simpa using hp)

theorem mask_eq (bit : Std.U8) (hb : bit.val < 2) :
    (core.num.U8.wrapping_sub 0#u8 bit = 255#u8) ↔ bit.val = 1 := by
  rcases (by omega : bit.val = 0 ∨ bit.val = 1) with h | h
  · have : bit = 0#u8 := UScalar.eq_of_val_eq (by rw [h]; rfl)
    subst this; simp only [h]; decide
  · have : bit = 1#u8 := UScalar.eq_of_val_eq (by rw [h]; rfl)
    subst this; simp only [h]; decide

open EdwardsGroup in
theorem ct_loop_value (scalar : Array Std.U8 32#usize) (iter : core.ops.range.Range Std.Usize)
    (result temp : GeP3) (P0 : Point) (hend : iter.end.val = 256) (hs : iter.start.val ≤ 256)
    (hr : Rep result ((kN scalar % 2 ^ iter.start.val) • P0).1)
    (ht : Rep temp ((2 ^ iter.start.val) • P0).1) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop iter scalar result temp
      ⦃ r => Rep r (kN scalar • P0).1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop
  apply loop.spec_decr_nat
    (measure := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) => 256 - st.1.start.val)
    (inv := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) =>
      st.1.end.val = 256 ∧ st.1.start.val ≤ 256 ∧
        Rep st.2.1 ((kN scalar % 2 ^ st.1.start.val) • P0).1 ∧ Rep st.2.2 ((2 ^ st.1.start.val) • P0).1)
  · rintro ⟨it, res, tmp⟩ ⟨he, hle, hres, htmp⟩
    unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop.body
    step as ⟨o, it1, ho, hend1⟩
    simp only at he hle hres htmp
    split
    · simp only [WP.spec_ok]
      by_cases hlt : it.start.val < it.end.val
      · rw [if_pos hlt] at ho; cases ho.1
      · have h256 : it.start.val = 256 := by omega
        rw [h256, Nat.mod_eq_of_lt (kN_lt scalar)] at hres
        exact hres
    · rename_i i
      by_cases hlt : it.start.val < it.end.val
      · rw [if_pos hlt] at ho
        obtain ⟨hsome, hstart⟩ := ho
        cases hsome
        step
        step
        step
        step
        step
        have hb : bit.val = kN scalar / 2 ^ it.start.val % 2 := by
          rw [kN_bit scalar _ (by omega), bit_post1, ← byte_idx_post, ← bit_idx_post]
          have hbl : byte_idx.val < scalar.val.length := by simp; omega
          simp [i2_post1, i1_post, Nat.shiftRight_eq_div_pow, Nat.and_one_is_mod,
            List.getElem?_eq_getElem hbl]
        have htmp' : (2 ^ (it.start.val + 1)) • P0 = 2 ^ it.start.val • P0 + 2 ^ it.start.val • P0 := by
          rw [pow_succ, mul_two, add_nsmul]
        refine add_then res tmp _ _ hres htmp (Subtype.property _) (Subtype.property _) _ _
          fun sp3 hsp3 => ?_
        simp only [crypto.asymmetric.ed25519.point.scalarmult.ct_byte_mask, bind_tc_ok]
        step with ge_cmov_eq res sp3 _ as ⟨res1, hres1⟩
        refine double_then tmp _ htmp (Subtype.property _) _ _ fun tmp1 htmp1 => ?_
        simp only [WP.spec_ok]
        refine ⟨by rw [hend1]; exact he, by omega, ?_, ?_, by omega⟩
        · rw [hstart, Nat.mod_pow_succ, ← hb]
          have hb2 : bit.val < 2 := by rw [hb]; exact Nat.mod_lt _ (by norm_num)
          by_cases h1 : bit.val = 1
          · rw [if_pos ((mask_eq bit hb2).mpr h1)] at hres1
            rw [hres1, h1, mul_one, add_nsmul]; exact hsp3
          · rw [if_neg (fun h => h1 ((mask_eq bit hb2).mp h))] at hres1
            rw [hres1, show bit.val = 0 by omega, mul_zero, add_zero]; exact hres
        · rw [hstart, htmp']; exact htmp1
      · rw [if_neg hlt] at ho
        cases ho.1
  · exact ⟨hend, hs, hr, ht⟩

open EdwardsGroup in
/-- `ge_scalarmult_ct` returns [k]P for the 256-bit little-endian k the
    scalar bytes encode. -/
theorem ct_value (p : GeP3) (P0 : Point) (scalar : Array Std.U8 32#usize) (hp : Rep p P0.1) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct p scalar
      ⦃ r => Rep r (kN scalar • P0).1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct
  step with identity_rep as ⟨r0, hr0⟩
  exact ct_loop_value scalar _ r0 p P0 rfl (by simp)
    (by convert hr0 using 1; show ((kN scalar % 2 ^ 0) • P0 : Point).1 = _; rw [pow_zero, Nat.mod_one, zero_smul]; rfl)
    (by simpa using hp)

theorem modP_iff (a b : Int) : a % P = b % P ↔ (a : F) = b := by
  have e : P = ((2 ^ 255 - 19 : ℕ) : ℤ) := by unfold P; norm_num
  rw [e, ZMod.intCast_eq_intCast_iff']

open EdwardsGroup in
theorem double_point (n : ℕ) (P0 : Point) :
    EdwardsGroup.add dD (n • P0).1 (n • P0).1 = ((2 * n) • P0).1 := by
  rw [two_mul, add_nsmul]; rfl

open EdwardsGroup in
/-- `ge_has_large_order` says no exactly when [8]P is the identity, so it
    refuses exactly the points of small order. -/
theorem large_order_value (p : GeP3) (P0 : Point) (hp : Rep p P0.1) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_has_large_order p ⦃ b =>
      b = true ↔ 8 • P0 ≠ 0 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_has_large_order
  have hp1 : Rep p (1 • P0).1 := by rwa [one_smul]
  refine double_then p _ hp1 (Subtype.property _) _ _ fun p2 hp2 => ?_
  rw [double_point] at hp2
  refine double_then p2 _ hp2 (Subtype.property _) _ _ fun p4 hp4 => ?_
  rw [double_point] at hp4
  refine double_then p4 _ hp4 (Subtype.property _) _ _ fun p8 hp8 => ?_
  rw [double_point] at hp8
  obtain ⟨⟨bx, by8, bz, -⟩, hz, hx, hy, -⟩ := hp8
  step with PointLadder.is_zero_spec p8.x (PointLadder.bd_limbs bx) as ⟨xz, hxz⟩
  step with PointLadder.equal_spec p8.y p8.z (PointLadder.bd_limbs by8) (PointLadder.bd_limbs bz) as ⟨yz, hyz⟩
  have ex : xz = true ↔ ((8 • P0 : Point).1.1 = 0) := by
    rw [hxz, show (0 : Int) = 0 % P by rfl, modP_iff, hx]; push_cast
    exact ⟨fun h => (mul_eq_zero.mp h).resolve_right hz, fun h => by rw [h, zero_mul]⟩
  have ey : yz = true ↔ ((8 • P0 : Point).1.2 = 1) := by
    rw [hyz, modP_iff, hy]
    exact ⟨fun h => mul_right_cancel₀ hz (by rw [h, one_mul]), fun h => by rw [h, one_mul]⟩
  have e0 : (8 • P0 = 0) ↔ ((8 • P0 : Point).1.1 = 0 ∧ (8 • P0 : Point).1.2 = 1) := by
    rw [Subtype.ext_iff, Prod.ext_iff]; rfl
  simp only [ne_eq, e0]
  split
  · rename_i hx0
    simp only [bind_tc_ok, WP.spec_ok, decide_eq_true_eq, ey]
    exact ⟨fun h hab => h hab.2, fun h hb => h ⟨ex.mp hx0, hb⟩⟩
  · rename_i hx0
    simp only [bind_tc_ok, WP.spec_ok, decide_eq_true_eq, Bool.false_eq_true, not_false_eq_true, true_iff]
    exact fun hab => hx0 (ex.mpr hab.1)

/-- The affine coordinates of the Ed25519 base point: y = 4/5 and the even x. -/
def Bx : Int := 15112221349535400772501151409588531511454012693041857206046113283949847762202
def By : Int := 46316835694926478169428394003475163141307993866256225615783033603165251855960

abbrev baseEnc : Array Std.U8 32#usize :=
  Array.make 32#usize [88#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8,
    102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8,
    102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8, 102#u8,
    102#u8, 102#u8, 102#u8, 102#u8, 102#u8]

theorem enc_y : FieldTobytes.leval baseEnc.val % 2 ^ 255 = By := by
  simp [FieldTobytes.leval, Array.make, By]

theorem base_curve_int :
    (By * By - Bx * Bx) % P = (1 + feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D *
      (Bx * Bx) * (By * By)) % P := by
  unfold nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D
  simp [feV, Array.make, Bx, By]; unfold P; norm_num

theorem base_on_curve : OnCurve dD ((Bx : F), (By : F)) := by
  have h := (modP_iff _ _).mp base_curve_int
  push_cast at h
  simp only [OnCurve]; linear_combination h

/-- The base point as a point of the curve group. -/
def B : EdwardsGroup.Point := ⟨((Bx : F), (By : F)), base_on_curve⟩

/-- The point of the decoder crate, read in the ladder crate. -/
def conv (p : nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.GeP3) :
    GeP3 := { x := p.x, y := p.y, z := p.z, t := p.t }

theorem ite_bind {α β : Type} (c : Prop) [Decidable c] (a b : Result α) (k : α → Result β) :
    Bind.bind (ite c a b) k = ite c (Bind.bind a k) (Bind.bind b k) := by
  split <;> rfl

set_option maxRecDepth 100000 in
theorem unpack_same (s : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.pack.ge_unpack s =
      (do let o ← nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.pack.ge_unpack s
          ok (o.map conv)) := by
  unfold crypto.asymmetric.ed25519.point.pack.ge_unpack
    nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.pack.ge_unpack
  simp only [bind_assoc_eq, ite_bind, bind_tc_ok, Option.map_some, Option.map_none]
  congr!
  unfold crypto.asymmetric.ed25519.point.types.D
    nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D
  rfl

theorem base_x (x : Int) (hc : (By * By - x * x) % P = (1 +
      feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D * (x * x) *
        (By * By)) % P)
    (hp : x % P % 2 = 0) : (x : F) = Bx := by
  have h1 := (modP_iff _ _).mp hc
  have h0 := (modP_iff _ _).mp base_curve_int
  push_cast at h1 h0
  have hk : (1 + dD * (By : F) ^ 2) ≠ 0 := by
    intro h
    have : ((1 + feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D *
        (By * By)) : Int) % P = 0 % P := (modP_iff _ _).mpr (by push_cast; linear_combination h)
    revert this
    unfold nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D
    simp [feV, Array.make, By]; unfold P; norm_num
  have hsq : ((x : F) - Bx) * ((x : F) + Bx) = 0 :=
    mul_right_cancel₀ hk (by linear_combination h0 - h1)
  rcases mul_eq_zero.mp hsq with h | h
  · linear_combination h
  · exfalso
    have : x % P = (-Bx) % P := (modP_iff _ _).mpr (by push_cast; linear_combination h)
    rw [this] at hp
    revert hp; unfold P Bx; norm_num

set_option maxRecDepth 100000 in
/-- `ge_basepoint` returns the base point B, with limbs within 2^25. -/
theorem basepoint_rep : crypto.asymmetric.ed25519.point.pack.ge_basepoint ⦃ r => Rep r B.1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.pack.ge_basepoint
  rw [unpack_same]
  obtain ⟨o, ho, hs⟩ := WP.spec_imp_exists (PointDecode.ge_unpack_spec baseEnc)
  obtain ⟨o', ho', hn⟩ := WP.spec_imp_exists
    (PointDecodeComplete.ge_unpack_complete baseEnc Bx (by rw [enc_y]; unfold By P; norm_num)
      (by rw [enc_y]; exact base_curve_int) (fun h => by revert h; unfold Bx P; norm_num))
  rw [ho] at ho'; cases ho'
  rw [ho]
  rcases o with _ | p
  · exact absurd rfl hn
  simp only [bind_tc_ok, Option.map_some, WP.spec_ok]
  obtain ⟨hy, hc, hz, ht, hpar, bx, by', bz, bt⟩ := hs p rfl
  rw [enc_y] at hy
  have h31 : ((baseEnc.val[31]!).val : Int) / 128 = 0 := by simp [Array.make]
  rw [h31] at hpar
  have ey : (feV p.y : F) = By := by
    rw [← modP_iff, hy]; unfold By P; norm_num
  have hc' : (By * By - feV p.x * feV p.x) % P = (1 +
      feV nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.types.D *
        (feV p.x * feV p.x) * (By * By)) % P := by
    have := (modP_iff _ _).mp hc
    rw [modP_iff]; push_cast at this ⊢; rw [ey] at this; exact this
  have ex := base_x _ hc' hpar
  have et := (modP_iff _ _).mp ht
  push_cast at et
  have hz' : (feV p.z : F) = 1 := by rw [hz]; simp
  refine ⟨⟨bx, by', bz, bt⟩, ?_, ?_, ?_, ?_⟩ <;> dsimp only [conv, B] <;> rw [hz']
  · exact one_ne_zero
  · rw [mul_one]; exact ex
  · rw [mul_one]; exact ey
  · rw [mul_one]; exact et

open EdwardsGroup in
/-- `ge_scalarmult_base_ct` returns [k]B for the little-endian k the scalar
    bytes encode. -/
theorem base_ct_value (scalar : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_base_ct scalar
      ⦃ r => Rep r (kN scalar • B).1 ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_base_ct
  step with basepoint_rep as ⟨b, hb⟩
  exact ct_value b B scalar hb

end NonosExtraction.PointLadderValue
