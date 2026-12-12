/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The share loop of src/thought/kv/fork.rs is the model bump (TH-6, F-14).**
`absS` is the pool with the thoughts as the model state, as in
KvWriteBaseRefinement, over the types of the fork crate. `bump_loop_refines`:
the second loop of `fork` adds one share to each page of the parent and
names them in order, when the parent names no page twice, every page is in
the pool and no count is at MAX_SHARE.
-/

import NonosExtraction.ModThoughtKvFork.Funs
import Formal.Thought.KvRun

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_fork

set_option linter.hashCommand false

namespace NonosExtraction.KvFork

abbrev nums (l : List Std.U32) : List Nat := l.map (·.val)

/-- The share count of each page as the model reads it, 0 outside the pool. -/
def refsF (pool : thought.kv.types.Pool) : Nat → Nat :=
  fun p => (pool.refs.val.map (·.val)).getD p 0

/-- The pool with the thoughts `ts` as the model state, the free list head first. -/
def absS (pool : thought.kv.types.Pool) (ts : List (List Nat)) : Formal.Thought.Kv.St :=
  ⟨pool.refs.length, refsF pool, (pool.free.val.map (·.val)).reverse, ts⟩

/-- After `k` pages: those `k` named in order, one more share of each. -/
def BInv (pool : thought.kv.types.Pool) (v : alloc.vec.Vec Std.U32)
    (x : thought.kv.types.Pool × Std.Usize × alloc.vec.Vec Std.U32) : Prop :=
  x.2.1.val ≤ v.length ∧ x.1.refs.length = pool.refs.length ∧ x.1.free = pool.free ∧
  x.2.2.val = v.val.take x.2.1.val ∧
  ∀ p, refsF x.1 p = refsF pool p + (nums (v.val.take x.2.1.val)).count p

theorem bump_loop_refines (pool : thought.kv.types.Pool) (v : alloc.vec.Vec Std.U32)
    (hnd : (nums v.val).Nodup) (hlt : ∀ p ∈ v.val, p.val < pool.refs.length)
    (hmax : ∀ p ∈ v.val, refsF pool p.val < 65535)
    (x : thought.kv.types.Pool × Std.Usize × alloc.vec.Vec Std.U32) (hx : BInv pool v x) :
    thought.kv.fork.fork_loop0_loop0 x.1 v x.2.1 x.2.2 ⦃ r =>
      r.1.refs.length = pool.refs.length ∧ r.1.free = pool.free ∧ r.2.val = v.val ∧
      ∀ p, refsF r.1 p = refsF pool p + (nums v.val).count p ⦄ := by
  unfold thought.kv.fork.fork_loop0_loop0
  apply loop.spec_decr_nat (measure := fun y => v.length + 1 - y.2.1.val) (inv := BInv pool v)
  · rintro ⟨pl, k, pg⟩ ⟨h1, h2, h3, h4, h5⟩
    dsimp only at h1 h2 h3 h4 h5
    unfold thought.kv.fork.fork_loop0_loop0.body
    by_cases hk : k < v.len
    · simp only [hk, if_true]
      have kl : k.val < v.val.length := by scalar_tac
      step as ⟨p, p_post⟩
      have hpm : p ∈ v.val := by rw [p_post]; exact List.getElem_mem kl
      have hpe : (UScalar.cast .Usize p).val = p.val := by scalar_tac
      have hpl : p.val < pl.refs.val.length := by
        have := hlt p hpm; simp only [alloc.vec.Vec.length] at h2 this; omega
      have hc0 : (nums (v.val.take k.val)).count p.val = 0 := by
        apply List.count_eq_zero_of_not_mem
        intro m
        have hs : nums v.val = nums (v.val.take k.val) ++ nums (v.val.drop k.val) := by
          simp [nums]
        rw [hs, List.nodup_append] at hnd
        have hd : p.val ∈ nums (v.val.drop k.val) := by
          rw [List.drop_eq_getElem_cons kl, ← p_post]; simp [nums]
        exact hnd.2.2 _ m _ hd rfl
      have hv : (pl.refs.val[p.val]'hpl).val = refsF pool p.val := by
        have := h5 p.val
        rw [hc0, Nat.add_zero] at this
        rw [← this]; simp [refsF, List.getD_eq_getElem?_getD, hpl]
      step*
      have ht : v.val.take (k.val + 1) = v.val.take k.val ++ [p] := by
        rw [List.take_succ_eq_append_getElem kl, p_post]
      have hs : (index_mut_back i4).val = pl.refs.val.set p.val i4 := by
        rw [i3_post2]; simp [i2_post, hpe]
      refine ⟨⟨by scalar_tac, ?_, h3, ?_, ?_⟩, by scalar_tac⟩
      · simp only [alloc.vec.Vec.length] at h2 ⊢; rw [hs, List.length_set]; exact h2
      · rw [pages1_post, h4, i5_post, ht]
      · intro x
        rw [i5_post, ht]
        simp only [refsF, hs, List.map_set, List.getD_eq_getElem?_getD, List.getElem?_set,
          List.length_map, nums, List.map_append, List.count_append]
        have h5x := h5 x
        simp only [refsF, nums, List.getD_eq_getElem?_getD] at h5x
        by_cases e : p.val = x
        · subst e
          have hc0' : List.count p.val (List.take k.val (List.map (·.val) v.val)) = 0 := by
            simpa [nums] using hc0
          have h4v : i4.val = refsF pool p.val + 1 := by
            rw [i4_post, i3_post1]; simp only [i2_post, hpe]; rw [hv]
          simp [hpl, h4v, hc0', refsF, List.getD_eq_getElem?_getD]
        · simpa [e, Ne.symm e] using h5x
    · simp only [hk, if_false, WP.spec_ok]
      have ke : k.val = v.val.length := by simp only [alloc.vec.Vec.length] at h1; scalar_tac
      rw [ke, List.take_length] at h4 h5
      exact ⟨h2, h3, h4, h5⟩
  · exact hx

end NonosExtraction.KvFork
