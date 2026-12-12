/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**A fork in src/thought/kv/fork.rs is the model fork (TH-6, F-14).**
`fork_refines`: for any pool and thought `j` whose pages are `parent`, the
extracted `fork` refuses exactly when the model refuses, and otherwise
returns a child naming the parent pages, with the pool the model leaves.
Its premises, that the parent names no page twice and only pages in the
pool, are Inv.t_nodup and Inv.t_lt.
-/

import NonosExtraction.KvForkBumpRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_fork

set_option linter.hashCommand false

namespace NonosExtraction.KvFork

theorem shares_refines (pool : thought.kv.types.Pool) (ts : List (List Nat)) (p : Std.U32) :
    thought.kv.types.Pool.shares pool p ⦃ v =>
      v.val = Formal.Thought.Kv.shares (absS pool ts) p.val ⦄ := by
  unfold thought.kv.types.Pool.shares
  step*
  · have e : (UScalar.cast .Usize p).val = p.val := by scalar_tac
    simp only [Formal.Thought.Kv.shares, absS, refsF, alloc.vec.Vec.length]
    rw [if_pos (by scalar_tac), List.getD_eq_getElem?_getD, List.getElem?_map,
      List.getElem?_eq_getElem (by scalar_tac)]
    simp [v_post, i2_post, e]
  · simp only [Formal.Thought.Kv.shares, absS, alloc.vec.Vec.length]
    rw [if_neg (by scalar_tac)]; rfl

theorem fork_refines (pool : thought.kv.types.Pool) (parent : thought.kv.types.Kv)
    (ts : List (List Nat)) (j : Nat) (ht : ts[j]? = some (nums parent.pages.val))
    (hnd : (nums parent.pages.val).Nodup) (hlt : ∀ p ∈ parent.pages.val, p.val < pool.refs.length) :
    thought.kv.fork.fork pool parent ⦃ r => match r.1 with
      | .Ok kv => Formal.Thought.Kv.fork (absS pool ts) j =
          .ok (absS r.2 (ts ++ [nums kv.pages.val])) ∧ kv.pages.val = parent.pages.val
      | .Err e => e = .Shared ∧ Formal.Thought.Kv.fork (absS pool ts) j = .error .shared ⦄ := by
  have hj : (absS pool ts).ts[j]? = some (nums parent.pages.val) := ht
  unfold thought.kv.fork.fork thought.kv.fork.fork_loop0
  apply loop.spec_decr_nat (measure := fun (k : Std.Usize) => parent.pages.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => k.val ≤ parent.pages.length ∧ ∀ c < k.val, ∀ p,
      parent.pages.val[c]? = some p → Formal.Thought.Kv.shares (absS pool ts) p.val < 65535)
  · rintro k ⟨h1, h2⟩
    unfold thought.kv.fork.fork_loop0.body
    by_cases hk : k < parent.pages.len
    · simp only [hk, if_true]
      have kl : k.val < parent.pages.val.length := by scalar_tac
      step as ⟨p, p_post⟩
      step with shares_refines pool ts p as ⟨v, hv⟩
      by_cases hm : v ≥ thought.kv.types.MAX_SHARE
      · have hm' : 65535 ≤ Formal.Thought.Kv.shares (absS pool ts) p.val := by
          rw [← hv]; simp [thought.kv.types.MAX_SHARE] at hm
          rw [show U16.rMax = 65535 from rfl] at hm; exact hm
        simp only [hm, if_true, WP.spec_ok, true_and]
        simp only [Formal.Thought.Kv.fork, hj, Formal.Thought.Kv.MAX]
        rw [if_pos]
        rw [List.any_eq_true]
        refine ⟨p.val, ?_, by simpa using hm'⟩
        simp only [nums, List.mem_map]; exact ⟨p, by rw [p_post]; exact List.getElem_mem kl, rfl⟩
      · simp only [hm, if_false]
        step*
        refine ⟨by scalar_tac, fun c hc q hq => ?_, by scalar_tac⟩
        by_cases e : c = k.val
        · subst e
          rw [List.getElem?_eq_getElem kl, ← p_post] at hq
          cases hq
          simp [thought.kv.types.MAX_SHARE] at hm
          rw [show U16.rMax = 65535 from rfl] at hm; omega
        · exact h2 c (by scalar_tac) q hq
    · simp only [hk, if_false]
      have hall : ∀ p ∈ parent.pages.val, Formal.Thought.Kv.shares (absS pool ts) p.val < 65535 := by
        intro p hp
        obtain ⟨c, hc, hce⟩ := List.mem_iff_getElem.mp hp
        exact h2 c (by scalar_tac) p (by rw [List.getElem?_eq_getElem hc, hce])
      have hmax : ∀ p ∈ parent.pages.val, refsF pool p.val < 65535 := by
        intro p hp
        have := hall p hp
        simp only [Formal.Thought.Kv.shares, absS, alloc.vec.Vec.length] at this
        rwa [if_pos (hlt p hp)] at this
      have hx0 : BInv pool parent.pages
          (pool, 0#usize, alloc.vec.Vec.with_capacity Std.U32 parent.pages.len) :=
        ⟨by simp, rfl, rfl, by simp [alloc.vec.Vec.with_capacity], by simp⟩
      step with bump_loop_refines pool parent.pages hnd hlt hmax _ hx0 as ⟨pool1, pages1, hb1, hb2, hb3, hb4⟩
      refine ⟨?_, hb3⟩
      simp only [Formal.Thought.Kv.fork, hj, Formal.Thought.Kv.MAX]
      rw [if_neg]
      · simp only [absS, hb3, hb1, hb2, Except.ok.injEq, Formal.Thought.Kv.St.mk.injEq, true_and, and_true]
        funext x
        rw [Formal.Thought.Kv.bump_spec, hb4]
      · intro h
        obtain ⟨x, hx, hxm⟩ := List.any_eq_true.mp h
        obtain ⟨p, hp, rfl⟩ := List.mem_map.mp hx
        have := hall p hp
        simp at hxm; omega
  · exact ⟨by simp, fun c hc => absurd hc (by simp)⟩

/-- A fork the Rust makes from a state the model reaches leads to a state the
    model reaches, with a child naming the parent pages. -/
theorem fork_reach {pool pool' : thought.kv.types.Pool} {parent kv : thought.kv.types.Kv}
    {ts : List (List Nat)} {j : Nat} (ht : ts[j]? = some (nums parent.pages.val))
    (r : Formal.Thought.Kv.Reach (absS pool ts)) (h : thought.kv.fork.fork pool parent = ok (.Ok kv, pool')) :
    Formal.Thought.Kv.Reach (absS pool' (ts ++ [nums kv.pages.val])) ∧ kv.pages.val = parent.pages.val := by
  have I := Formal.Thought.Kv.reach_inv r
  have tm : nums parent.pages.val ∈ (absS pool ts).ts := List.mem_of_getElem? ht
  have hs := fork_refines pool parent ts j ht (I.t_nodup _ tm)
    (fun p hp => I.t_lt _ tm p.val (List.mem_map_of_mem hp))
  rw [h] at hs
  obtain ⟨e, hp⟩ := by simpa using hs
  exact ⟨Formal.Thought.Kv.Reach.fork r e, hp⟩

#print axioms bump_loop_refines
#print axioms fork_refines
#print axioms fork_reach

end NonosExtraction.KvFork
