/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The scalar ladders of the Ed25519 arithmetic (F-11) on the extracted code of
src/crypto/asymmetric/ed25519/point/scalarmult.rs.

For a point whose limbs are within 2^25 of zero: `vartime_spec`,
`ge_scalarmult_vartime` never fails over its 256 rounds and returns a point
with limbs within 2^25; `ct_spec`, the same for the constant-time
`ge_scalarmult_ct`, whose conditional move picks one input limb by limb;
`has_large_order_spec`, `ge_has_large_order` never fails. So no field
operation of the ladders leaves the range its proof takes.

Each round is the bound specs of `ge_to_cached`, `ge_add`, `ge_double` and
`ge_p1p1_to_p3` chained (`Ok3`), with the loop proved once per ladder by
`loop.spec_decr_nat`.

What this does not say: that the ladders compute [k]P, which needs the
group law over the formulas of `PointAddRefinement.lean` and
`PointDoubleRefinement.lean`.
-/
import NonosExtraction.ModCryptoAsymmetricEd25519PointScalarmult.Funs
import NonosExtraction.PointAddRefinement

open Aeneas Aeneas.Std Result ControlFlow

namespace NonosExtraction.PointLadder

open nonos_m_crypto_asymmetric_ed25519_point_scalarmult
open NonosExtraction.FieldTobytes (P feV Limbs)
open NonosExtraction.PointDecode (Fe)
open NonosExtraction.PointAdd (Bd bd_mono)

abbrev GeP3 := crypto.asymmetric.ed25519.point.types.GeP3

/-- All four coordinates with limbs within 2^25 of zero. -/
def Ok3 (p : GeP3) : Prop := Bd (2 ^ 25) p.x ∧ Bd (2 ^ 25) p.y ∧ Bd (2 ^ 25) p.z ∧ Bd (2 ^ 25) p.t

set_option maxRecDepth 100000 in
theorem mul_b (a b : Fe) (ha : Bd (3 * 2 ^ 25) a) (hb : Bd (3 * 2 ^ 25) b) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b ⦃ r => Bd (2 ^ 25) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.arithmetic.fe_mul a b := rfl
  rw [e]; exact WP.spec_mono (PointAdd.mul_bd a b ha hb) fun _ h => h.2

theorem sq_b (a : Fe) (ha : Bd (3 * 2 ^ 25) a) :
    crypto.asymmetric.ed25519.field.arithmetic.fe_sq a ⦃ r => Bd (2 ^ 25) r ⦄ := by
  unfold crypto.asymmetric.ed25519.field.arithmetic.fe_sq; exact mul_b a a ha ha

theorem add_b (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_add a b ⦃ r => Bd (A + B) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.add.fe_add a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.add.fe_add a b := rfl
  rw [e]; exact WP.spec_mono (PointAdd.add_bd a b A B ha hb hAB) fun _ h => h.2

theorem sub_b (a b : Fe) (A B : Int) (ha : Bd A a) (hb : Bd B b) (hAB : A + B ≤ 2 ^ 31 - 1) :
    crypto.asymmetric.ed25519.field.add.fe_sub a b ⦃ r => Bd (A + B) r ⦄ := by
  have e : crypto.asymmetric.ed25519.field.add.fe_sub a b =
      nonos_m_crypto_asymmetric_ed25519_point_ops.crypto.asymmetric.ed25519.field.add.fe_sub a b := rfl
  rw [e]; exact WP.spec_mono (PointAdd.sub_bd a b A B ha hb hAB) fun _ h => h.2

theorem D2_b : Bd (3 * 2 ^ 25) crypto.asymmetric.ed25519.point.types.D2 := by
  intro i hi; unfold crypto.asymmetric.ed25519.point.types.D2
  interval_cases i <;> simp [Array.make]

theorem identity_spec : crypto.asymmetric.ed25519.point.ops.ge_identity ⦃ p => Ok3 p ⦄ := by
  have hz : Bd (2 ^ 25) (Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := by
    intro i hi; interval_cases i <;> simp [Array.make]
  have ho : Bd (2 ^ 25) (Array.make 10#usize [1#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := by
    intro i hi; interval_cases i <;> simp [Array.make]
  have ez : crypto.asymmetric.ed25519.field.types.Fe.zero =
      ok (Array.make 10#usize [0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := rfl
  have eo : crypto.asymmetric.ed25519.field.types.Fe.one =
      ok (Array.make 10#usize [1#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32, 0#i32]) := rfl
  unfold crypto.asymmetric.ed25519.point.ops.ge_identity crypto.asymmetric.ed25519.point.types.GeP3.identity
  rw [ez, eo]
  simp only [bind_tc_ok, WP.spec_ok]
  exact ⟨hz, ho, ho, hz⟩

theorem cached_spec (q : GeP3) (hq : Ok3 q) :
    crypto.asymmetric.ed25519.point.ops.ge_to_cached q ⦃ c =>
      Bd (2 ^ 26) c.y_plus_x ∧ Bd (2 ^ 26) c.y_minus_x ∧ Bd (2 ^ 25) c.z ∧ Bd (2 ^ 25) c.t2d ⦄ := by
  obtain ⟨hx, hy, hz, ht⟩ := hq
  unfold crypto.asymmetric.ed25519.point.ops.ge_to_cached crypto.asymmetric.ed25519.field.types.fe_copy
  step with add_b q.y q.x _ _ hy hx (by norm_num) as ⟨a, ha⟩
  step with sub_b q.y q.x _ _ hy hx (by norm_num) as ⟨b, hb⟩
  step with mul_b q.t _ (bd_mono ht (by norm_num)) D2_b as ⟨t2d, ht2d⟩
  exact ⟨by simpa using ha, by simpa using hb, hz, ht2d⟩

theorem add_spec (p : GeP3) (c : crypto.asymmetric.ed25519.point.types.GeCached) (hp : Ok3 p)
    (hc : Bd (2 ^ 26) c.y_plus_x ∧ Bd (2 ^ 26) c.y_minus_x ∧ Bd (2 ^ 25) c.z ∧ Bd (2 ^ 25) c.t2d) :
    crypto.asymmetric.ed25519.point.ops.ge_add p c ⦃ r =>
      Bd (3 * 2 ^ 25) r.x ∧ Bd (3 * 2 ^ 25) r.y ∧ Bd (3 * 2 ^ 25) r.z ∧ Bd (3 * 2 ^ 25) r.t ⦄ := by
  obtain ⟨hx, hy, hz, ht⟩ := hp
  obtain ⟨ca, cb, cz, ct⟩ := hc
  unfold crypto.asymmetric.ed25519.point.ops.ge_add
  step with add_b p.y p.x _ _ hy hx (by norm_num) as ⟨ypx, bypx⟩
  step with sub_b p.y p.x _ _ hy hx (by norm_num) as ⟨ymx, bymx⟩
  step with mul_b ypx _ (bd_mono bypx (by norm_num)) (bd_mono ca (by norm_num)) as ⟨pp, bpp⟩
  step with mul_b ymx _ (bd_mono bymx (by norm_num)) (bd_mono cb (by norm_num)) as ⟨mm, bmm⟩
  step with mul_b p.t _ (bd_mono ht (by norm_num)) (bd_mono ct (by norm_num)) as ⟨tt, btt⟩
  step with mul_b p.z _ (bd_mono hz (by norm_num)) (bd_mono cz (by norm_num)) as ⟨zz, bzz⟩
  step with add_b zz zz _ _ bzz bzz (by norm_num) as ⟨zz2, bzz2⟩
  step with sub_b pp mm _ _ bpp bmm (by norm_num) as ⟨e, be⟩
  step with add_b pp mm _ _ bpp bmm (by norm_num) as ⟨h, bh⟩
  step with add_b zz2 tt _ _ bzz2 btt (by norm_num) as ⟨g, bg⟩
  step with sub_b zz2 tt _ _ bzz2 btt (by norm_num) as ⟨f, bf⟩
  exact ⟨bd_mono be (by norm_num), bd_mono bh (by norm_num), bd_mono bg (by norm_num),
    bd_mono bf (by norm_num)⟩

theorem p1p1_spec (r : crypto.asymmetric.ed25519.point.types.GeP1P1)
    (h : Bd (3 * 2 ^ 25) r.x ∧ Bd (3 * 2 ^ 25) r.y ∧ Bd (3 * 2 ^ 25) r.z ∧ Bd (3 * 2 ^ 25) r.t) :
    crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3 r ⦃ p => Ok3 p ⦄ := by
  obtain ⟨hx, hy, hz, ht⟩ := h
  unfold crypto.asymmetric.ed25519.point.ops.ge_p1p1_to_p3
  step with mul_b r.x r.t hx ht as ⟨x, bx⟩
  step with mul_b r.y r.z hy hz as ⟨y, by'⟩
  step with mul_b r.z r.t hz ht as ⟨z, bz⟩
  step with mul_b r.x r.y hx hy as ⟨t, bt⟩
  exact ⟨bx, by', bz, bt⟩

theorem to_p2_spec (p : GeP3) :
    crypto.asymmetric.ed25519.point.types.GeP3.to_p2 p ⦃ g => g.x = p.x ∧ g.y = p.y ∧ g.z = p.z ⦄ := by
  simp [crypto.asymmetric.ed25519.point.types.GeP3.to_p2]

theorem double_spec (p : crypto.asymmetric.ed25519.point.types.GeP2)
    (hx : Bd (2 ^ 25) p.x) (hy : Bd (2 ^ 25) p.y) (hz : Bd (2 ^ 25) p.z) :
    crypto.asymmetric.ed25519.point.ops.ge_double p ⦃ r =>
      Bd (3 * 2 ^ 25) r.x ∧ Bd (3 * 2 ^ 25) r.y ∧ Bd (3 * 2 ^ 25) r.z ∧ Bd (3 * 2 ^ 25) r.t ⦄ := by
  unfold crypto.asymmetric.ed25519.point.ops.ge_double
  step with sq_b p.x (bd_mono hx (by norm_num)) as ⟨xx, bxx⟩
  step with sq_b p.y (bd_mono hy (by norm_num)) as ⟨yy, byy⟩
  step with add_b p.z p.z _ _ hz hz (by norm_num) as ⟨z2, bz2⟩
  step with mul_b z2 p.z (bd_mono bz2 (by norm_num)) (bd_mono hz (by norm_num)) as ⟨zz2, bzz2⟩
  step with add_b p.x p.y _ _ hx hy (by norm_num) as ⟨xpy, bxpy⟩
  step with sq_b xpy (bd_mono bxpy (by norm_num)) as ⟨xpy2, bxpy2⟩
  step with add_b yy xx _ _ byy bxx (by norm_num) as ⟨ypx, bypx⟩
  step with sub_b yy xx _ _ byy bxx (by norm_num) as ⟨ymx, bymx⟩
  step with sub_b xpy2 ypx _ _ bxpy2 bypx (by norm_num) as ⟨e, be⟩
  step with sub_b zz2 ymx _ _ bzz2 bymx (by norm_num) as ⟨f, bf⟩
  exact ⟨bd_mono be (by norm_num), bd_mono bypx (by norm_num), bd_mono bymx (by norm_num),
    bd_mono bf (by norm_num)⟩

theorem vartime_loop_spec (scalar : Array Std.U8 32#usize) (iter : core.ops.range.Range Std.Usize)
    (result temp : GeP3) (hend : iter.end.val = 256) (hs : iter.start.val ≤ 256)
    (hr : Ok3 result) (ht : Ok3 temp) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop iter scalar result temp
      ⦃ p => Ok3 p ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop
  apply loop.spec_decr_nat
    (measure := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) => 256 - st.1.start.val)
    (inv := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) =>
      st.1.end.val = 256 ∧ st.1.start.val ≤ 256 ∧ Ok3 st.2.1 ∧ Ok3 st.2.2)
  · rintro ⟨it, res, tmp⟩ ⟨he, hle, hres, htmp⟩
    unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime_loop.body
    step as ⟨o, it1, ho, hend1⟩
    simp only at he hle hres htmp
    split
    · simp only [WP.spec_ok]; exact hres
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
        split
        · step with cached_spec tmp htmp as ⟨gc, c1, c2, c3, c4⟩
          step with add_spec res gc hres ⟨c1, c2, c3, c4⟩ as ⟨sum, s1, s2, s3, s4⟩
          step with p1p1_spec sum ⟨s1, s2, s3, s4⟩ as ⟨res1, hres1⟩
          step with to_p2_spec tmp as ⟨gp, ex, ey, ez⟩
          step with double_spec gp (ex ▸ htmp.1) (ey ▸ htmp.2.1) (ez ▸ htmp.2.2.1) as ⟨r, h1, h2, h3, h4⟩
          step with p1p1_spec r ⟨h1, h2, h3, h4⟩ as ⟨tmp1, htmp1⟩
          exact ⟨by rw [hend1]; exact he, by omega, hres1, htmp1, by omega⟩
        · step with to_p2_spec tmp as ⟨gp, ex, ey, ez⟩
          step with double_spec gp (ex ▸ htmp.1) (ey ▸ htmp.2.1) (ez ▸ htmp.2.2.1) as ⟨r, h1, h2, h3, h4⟩
          step with p1p1_spec r ⟨h1, h2, h3, h4⟩ as ⟨tmp1, htmp1⟩
          exact ⟨by rw [hend1]; exact he, by omega, hres, htmp1, by omega⟩
      · rw [if_neg hlt] at ho
        cases ho.1
  · exact ⟨hend, hs, hr, ht⟩


/-- For a point whose limbs are within 2^25 of zero, `ge_scalarmult_vartime`
    never fails over its 256 rounds, so no field operation of the ladder
    leaves the range its proof takes, and it returns a point with limbs
    within 2^25. -/
theorem vartime_spec (p : GeP3) (scalar : Array Std.U8 32#usize) (hp : Ok3 p) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime p scalar ⦃ r => Ok3 r ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_vartime
  step with identity_spec as ⟨r0, hr0⟩
  exact vartime_loop_spec scalar _ r0 p rfl (by simp) hr0 hp

theorem bd_limbs {f : Fe} (h : Bd (2 ^ 25) f) : Limbs f := fun i hi => by have := h i hi; omega

set_option maxRecDepth 100000 in
theorem equal_spec (a b : Fe) (ha : Limbs a) (hb : Limbs b) :
    crypto.asymmetric.ed25519.field.compare.fe_equal a b ⦃ r => r = true ↔ feV a % P = feV b % P ⦄ := by
  have e : crypto.asymmetric.ed25519.field.compare.fe_equal a b =
      nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.field.compare.fe_equal a b := rfl
  rw [e]; exact PointDecode.equal_spec a b ha hb

set_option maxRecDepth 100000 in
theorem is_zero_spec (f : Fe) (hf : Limbs f) :
    crypto.asymmetric.ed25519.field.compare.fe_is_zero f ⦃ r => r = true ↔ feV f % P = 0 ⦄ := by
  have e : crypto.asymmetric.ed25519.field.compare.fe_is_zero f =
      nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_is_zero f := rfl
  rw [e]
  obtain ⟨s, hs, -⟩ := WP.spec_imp_exists (FieldEqual.tobytes_spec f hf)
  obtain ⟨r, hr, -⟩ := WP.spec_imp_exists
    (ModCryptoUtilConstantTimeCompareRefinement.crypto_util_constant_time_compare_ct_eq_32_never_fails s
      (Array.repeat 32#usize 0#u8))
  have h : nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_is_zero f = ok r := by
    unfold nonos_m_crypto_asymmetric_ed25519_field_compare.crypto.asymmetric.ed25519.field.compare.fe_is_zero
    rw [hs, bind_tc_ok, FieldEqual.ct_same]
    exact hr
  rw [h]; simp only [WP.spec_ok]
  exact FieldEqual.fe_is_zero_spec f hf r h

/-- For a point whose limbs are within 2^25 of zero, `ge_has_large_order`
    never fails: its three doublings and its two tests stay within the
    ranges their proofs take. -/
theorem has_large_order_spec (p : GeP3) (hp : Ok3 p) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_has_large_order p ⦃ _ => True ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_has_large_order
  step with to_p2_spec p as ⟨g1, ex1, ey1, ez1⟩
  step with double_spec g1 (ex1 ▸ hp.1) (ey1 ▸ hp.2.1) (ez1 ▸ hp.2.2.1) as ⟨r1, a1, b1, c1, d1⟩
  step with p1p1_spec r1 ⟨a1, b1, c1, d1⟩ as ⟨p2, hp2⟩
  step with to_p2_spec p2 as ⟨g2, ex2, ey2, ez2⟩
  step with double_spec g2 (ex2 ▸ hp2.1) (ey2 ▸ hp2.2.1) (ez2 ▸ hp2.2.2.1) as ⟨r2, a2, b2, c2, d2⟩
  step with p1p1_spec r2 ⟨a2, b2, c2, d2⟩ as ⟨p4, hp4⟩
  step with to_p2_spec p4 as ⟨g3, ex3, ey3, ez3⟩
  step with double_spec g3 (ex3 ▸ hp4.1) (ey3 ▸ hp4.2.1) (ez3 ▸ hp4.2.2.1) as ⟨r3, a3, b3, c3, d3⟩
  step with p1p1_spec r3 ⟨a3, b3, c3, d3⟩ as ⟨p8, hp8⟩
  step with is_zero_spec p8.x (bd_limbs hp8.1) as ⟨xz, hxz⟩
  step with equal_spec p8.y p8.z (bd_limbs hp8.2.1) (bd_limbs hp8.2.2.1) as ⟨yz, hyz⟩
  split <;> simp

theorem i32_ext {x y : Std.I32} (h : x.bv = y.bv) : x = y := by
  cases x; cases y; simp_all

theorem and_ones (x : BitVec 32) : x &&& 4294967295#32 = x := by bv_decide

theorem cmov_loop_spec (a b sel : Fe) (m : Std.I32) (r : Array Std.I32 10#usize) (i : Std.Usize)
    (hm : (m = ~~~0#i32 ∧ sel = b) ∨ (m = 0#i32 ∧ sel = a)) (hi : i.val ≤ 10)
    (hr : ∀ j < i.val, r.val[j]! = sel.val[j]!) :
    crypto.asymmetric.ed25519.field.compare.fe_cmov_loop a b r m i ⦃ out =>
      ∀ j < 10, out.val[j]! = sel.val[j]! ⦄ := by
  unfold crypto.asymmetric.ed25519.field.compare.fe_cmov_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Fe × Fe × Array Std.I32 10#usize × Std.Usize) => 10 - st.2.2.2.val)
    (inv := fun (st : Fe × Fe × Array Std.I32 10#usize × Std.Usize) =>
      st.1 = a ∧ st.2.1 = b ∧ st.2.2.2.val ≤ 10 ∧ ∀ j < st.2.2.2.val, st.2.2.1.val[j]! = sel.val[j]!)
  · rintro ⟨a1, b1, r1, k⟩ ⟨ea, eb, hle, hall⟩
    simp only at ea eb hle hall ⊢
    subst ea eb
    unfold crypto.asymmetric.ed25519.field.compare.fe_cmov_loop.body
    split
    · step*
      have h6 : i6 = sel.val[k.val]! := by
        have hlen : k.val < sel.val.length := by scalar_tac
        rw [getElem!_pos sel.val k.val hlen]
        have hz : (0#i32 : Std.I32).bv = 0#32 := by rfl
        apply i32_ext
        rcases hm with ⟨hm, hs⟩ | ⟨hm, hs⟩
        · subst hs
          simp only [i6_post2, i3_post2, i5_post2, i2_post, hm, IScalar.bv_not, hz, i4_post]
          simp
          exact and_ones _
        · subst hs
          simp only [i6_post2, i3_post2, i5_post2, i2_post, hm, IScalar.bv_not, hz, i1_post]
          simp
          exact and_ones _
      refine ⟨by scalar_tac, fun j hj => ?_, by scalar_tac⟩
      rw [a1_post]
      by_cases hji : j = k.val
      · subst hji
        have hl : k.val < r1.val.length := by scalar_tac
        rw [h6]
        simp [List.getElem?_set_self hl]
      · have := hall j (by scalar_tac); simp_all
    · simp only [WP.spec_ok]
      intro j hj
      exact hall j (by scalar_tac)
  · exact ⟨rfl, rfl, hi, hr⟩


theorem cmov_spec (a b : Fe) (mask : Std.U8) (A : Int) (ha : Bd A a) (hb : Bd A b) :
    crypto.asymmetric.ed25519.field.compare.fe_cmov a b mask ⦃ r => Bd A r ⦄ := by
  unfold crypto.asymmetric.ed25519.field.compare.fe_cmov
  split
  · step with cmov_loop_spec a b b _ (Array.repeat 10#usize 0#i32) 0#usize (Or.inl ⟨rfl, rfl⟩) (by simp) (by simp) as ⟨r, hr⟩
    intro j hj; rw [hr j hj]; exact hb j hj
  · step with cmov_loop_spec a b a _ (Array.repeat 10#usize 0#i32) 0#usize (Or.inr ⟨rfl, rfl⟩) (by simp) (by simp) as ⟨r, hr⟩
    intro j hj; rw [hr j hj]; exact ha j hj

theorem ge_cmov_spec (a b : GeP3) (mask : Std.U8) (ha : Ok3 a) (hb : Ok3 b) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_cmov a b mask ⦃ r => Ok3 r ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_cmov
  step with cmov_spec a.x b.x mask _ ha.1 hb.1 as ⟨x, hx⟩
  step with cmov_spec a.y b.y mask _ ha.2.1 hb.2.1 as ⟨y, hy⟩
  step with cmov_spec a.z b.z mask _ ha.2.2.1 hb.2.2.1 as ⟨z, hz⟩
  step with cmov_spec a.t b.t mask _ ha.2.2.2 hb.2.2.2 as ⟨t, ht⟩
  exact ⟨hx, hy, hz, ht⟩

theorem ct_loop_spec (scalar : Array Std.U8 32#usize) (iter : core.ops.range.Range Std.Usize)
    (result temp : GeP3) (hend : iter.end.val = 256) (hs : iter.start.val ≤ 256)
    (hr : Ok3 result) (ht : Ok3 temp) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop iter scalar result temp
      ⦃ p => Ok3 p ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop
  apply loop.spec_decr_nat
    (measure := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) => 256 - st.1.start.val)
    (inv := fun (st : core.ops.range.Range Std.Usize × GeP3 × GeP3) =>
      st.1.end.val = 256 ∧ st.1.start.val ≤ 256 ∧ Ok3 st.2.1 ∧ Ok3 st.2.2)
  · rintro ⟨it, res, tmp⟩ ⟨he, hle, hres, htmp⟩
    unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct_loop.body
    step as ⟨o, it1, ho, hend1⟩
    simp only at he hle hres htmp
    split
    · simp only [WP.spec_ok]; exact hres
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
        step with cached_spec tmp htmp as ⟨gc, c1, c2, c3, c4⟩
        step with add_spec res gc hres ⟨c1, c2, c3, c4⟩ as ⟨sum, s1, s2, s3, s4⟩
        step with p1p1_spec sum ⟨s1, s2, s3, s4⟩ as ⟨sp3, hsp3⟩
        simp only [crypto.asymmetric.ed25519.point.scalarmult.ct_byte_mask, bind_tc_ok]
        step with ge_cmov_spec res sp3 _ hres hsp3 as ⟨res1, hres1⟩
        step with to_p2_spec tmp as ⟨gp, ex, ey, ez⟩
        step with double_spec gp (ex ▸ htmp.1) (ey ▸ htmp.2.1) (ez ▸ htmp.2.2.1) as ⟨r, h1, h2, h3, h4⟩
        step with p1p1_spec r ⟨h1, h2, h3, h4⟩ as ⟨tmp1, htmp1⟩
        exact ⟨by rw [hend1]; exact he, by omega, hres1, htmp1, by omega⟩
      · rw [if_neg hlt] at ho
        cases ho.1
  · exact ⟨hend, hs, hr, ht⟩

/-- For a point whose limbs are within 2^25 of zero, the constant-time
    `ge_scalarmult_ct` never fails over its 256 rounds and returns a point
    with limbs within 2^25. -/
theorem ct_spec (p : GeP3) (scalar : Array Std.U8 32#usize) (hp : Ok3 p) :
    crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct p scalar ⦃ r => Ok3 r ⦄ := by
  unfold crypto.asymmetric.ed25519.point.scalarmult.ge_scalarmult_ct
  step with identity_spec as ⟨r0, hr0⟩
  exact ct_loop_spec scalar _ r0 p rfl (by simp) hr0 hp

#print axioms vartime_spec
#print axioms ct_spec
#print axioms has_large_order_spec

end NonosExtraction.PointLadder
