/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**Releasing a thought in src/thought/kv/free.rs is the model (TH-6, F-14).**
`release_refines`: for any pool and thought `j` whose pages are `kv`, the
extracted `release` leaves the share counts and the free list the model
`release` leaves. Its premise bounds the free list so that a push cannot
pass the largest Vec length.
-/

import NonosExtraction.KvReleaseBaseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_free

set_option linter.hashCommand false

namespace NonosExtraction.KvFree

theorem release_refines (pool : thought.kv.types.Pool) (kv : thought.kv.types.Kv)
    (ts : List (List Nat)) (j : Nat) (ht : ts[j]? = some (nums kv.pages.val))
    (hroom : pool.free.length + kv.pages.length < Usize.max) :
    thought.kv.free.release pool kv ⦃ r =>
      Formal.Thought.Kv.release (absS pool ts) j = .ok (absS r (ts.eraseIdx j)) ⦄ := by
  unfold thought.kv.free.release thought.kv.free.release_loop
  apply loop.spec_decr_nat (measure := fun y => kv.pages.length + 1 - y.2.val) (inv := RInv pool kv)
  · rintro ⟨pl, k⟩ ⟨h1, h2, h3, h4⟩
    dsimp only at h1 h2 h3 h4
    unfold thought.kv.free.release_loop.body
    by_cases hk : k < kv.pages.len
    · simp only [hk, if_true]
      have kl : k.val < kv.pages.val.length := by scalar_tac
      step as ⟨pg, pg_post⟩
      step as ⟨p, p_post⟩
      have hpe : p.val = pg.val := by rw [p_post]; scalar_tac
      have htk : nums (kv.pages.val.take (k.val + 1)) = nums (kv.pages.val.take k.val) ++ [pg.val] := by
        rw [List.take_succ_eq_append_getElem kl, pg_post]
        simp only [nums, List.map_append, List.map_cons, List.map_nil]
      have hn : pl.refs.val.length = pool.refs.length := by simpa [alloc.vec.Vec.length] using h2
      have hD : ∀ (r : Nat → Nat) (f : List Nat), Formal.Thought.Kv.drop pool.refs.length (r, f) [pg.val] =
          if pg.val < pool.refs.length ∧ 0 < r pg.val then
            (Formal.Thought.Kv.upd r pg.val (r pg.val - 1), if r pg.val - 1 = 0 then pg.val :: f else f)
          else (r, f) := by
        intro r f; simp only [Formal.Thought.Kv.drop]
      have hx4 : ∀ (pl' : thought.kv.types.Pool) (i4 : Std.Usize), i4.val = k.val + 1 →
          (refsF pl', (nums pl'.free.val).reverse) =
            Formal.Thought.Kv.drop pool.refs.length (refsF pl, (nums pl.free.val).reverse) [pg.val] →
          (refsF pl', (nums pl'.free.val).reverse) = Formal.Thought.Kv.drop pool.refs.length
            (refsF pool, (nums pool.free.val).reverse) (nums (kv.pages.val.take i4.val)) := by
        intro pl' i4 hi e; rw [hi, htk, drop_append, ← h4, e]
      by_cases hp : p < pl.refs.len
      · simp only [hp, if_true]
        step as ⟨y, y_post⟩
        have hpl : pg.val < pl.refs.val.length := by scalar_tac
        have hyv : y.val = refsF pl pg.val := by
          simp [y_post, refsF, List.getD_eq_getElem?_getD, hpe, hpl]
        by_cases hpos : y > 0#u16
        · simp only [hpos, if_true]
          step as ⟨pr, hpr1, hpr2⟩
          obtain ⟨i5, back⟩ := pr
          dsimp only at hpr1 hpr2 ⊢
          have hb : ∀ v, (back v).val = pl.refs.val.set p.val v := by intro v; rw [hpr2]; simp
          have hi5 : i5.val = refsF pl pg.val := by rw [hpr1, ← y_post]; exact hyv
          step as ⟨i6, i6_post1, i6_post2⟩
          step as ⟨i7, i7_post⟩
          have hi7 : i7.val = refsF pl pg.val - 1 := by
            rw [i7_post]; simp [hb, hpe, i6_post1, hi5]
          have hcond : pg.val < pool.refs.length ∧ 0 < refsF pl pg.val := ⟨by omega, by scalar_tac⟩
          have hr : ∀ (v : U16) (f : alloc.vec.Vec Std.U32), v.val = refsF pl pg.val - 1 →
              refsF { refs := back v, free := f } =
                Formal.Thought.Kv.upd (refsF pl) pg.val (refsF pl pg.val - 1) := by
            intro v f hv; funext z
            simp only [refsF, hb, Formal.Thought.Kv.upd, List.map_set, List.getD_eq_getElem?_getD,
              List.getElem?_set, List.length_map, hpe]
            by_cases e : z = pg.val
            · subst e; simp [hpl]; rw [hv]; simp [refsF, List.getD_eq_getElem?_getD, hpl]
            · simp [e, Ne.symm e]
          by_cases hz : i7 = 0#u16
          · simp only [hz, if_true]
            have hc : (UScalar.cast .U32 p).val = pg.val := by
              rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by rw [hpe]; scalar_tac), hpe]
            step as ⟨c32, hc32⟩
            step as ⟨fv, hfv⟩
            step as ⟨i4, hi4⟩
            refine ⟨⟨by scalar_tac, ?_, ?_, hx4 _ _ hi4 ?_⟩, by scalar_tac⟩
            · simp only [alloc.vec.Vec.length, hb, List.length_set]; exact h2
            · simp only [alloc.vec.Vec.length, hfv, List.length_append] at h3 ⊢; simp; omega
            · dsimp only
              rw [hD, if_pos hcond, hr i6 _ (by rw [i6_post1, hi5])]
              have : refsF pl pg.val - 1 = 0 := by rw [← hi7, hz]; rfl
              simp [this, hfv, nums, hc32, hc]
          · simp only [hz, if_false]
            step*
            refine ⟨⟨by scalar_tac, ?_, by scalar_tac, hx4 _ _ (by scalar_tac) ?_⟩, by scalar_tac⟩
            · simp only [alloc.vec.Vec.length, hb, List.length_set]; exact h2
            · rw [hD, if_pos hcond, hr i6 _ (by rw [i6_post1, hi5])]
              have : ¬ refsF pl pg.val - 1 = 0 := by rw [← hi7]; scalar_tac
              simp [this]
        · simp only [hpos, if_false]
          step*
          refine ⟨⟨by scalar_tac, h2, by scalar_tac, hx4 _ _ (by scalar_tac) ?_⟩, by scalar_tac⟩
          rw [hD, if_neg (by scalar_tac)]
      · simp only [hp, if_false]
        step*
        refine ⟨⟨by scalar_tac, h2, by scalar_tac, hx4 _ _ (by scalar_tac) ?_⟩, by scalar_tac⟩
        rw [hD, if_neg (by scalar_tac)]
    · simp only [hk, if_false, WP.spec_ok]
      have ke : k.val = kv.pages.val.length := by simp only [alloc.vec.Vec.length] at h1; scalar_tac
      rw [ke, List.take_length] at h4
      simp only [Formal.Thought.Kv.release]
      rw [show (absS pool ts).ts[j]? = some (nums kv.pages.val) from ht]
      simp only [absS, ← h4, h2]
  · exact ⟨by simp, rfl, by simp, by simp [Formal.Thought.Kv.drop]⟩

#print axioms release_refines

end NonosExtraction.KvFree
