/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**Growing a thought in src/thought/kv/write.rs is the model (TH-6, F-14).**
`append_refines`: for any pool and thought `j` whose pages are `kv`, the
extracted `append` has the outcome the model `append` has, and on success
leaves the pool and the pages the model leaves.
-/

import NonosExtraction.KvIsolateRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_write

set_option linter.hashCommand false

namespace NonosExtraction.KvWrite

theorem append_refines (pool : thought.kv.types.Pool) (kv : thought.kv.types.Kv)
    (ts : List (List Nat)) (j : Nat) (ht : ts[j]? = some (nums kv.pages.val))
    (hfree : ∀ q ∈ pool.free.val, q.val < pool.refs.length)
    (hlen : kv.pages.val.length < Usize.max) :
    thought.kv.write.append pool kv ⦃ r => match r.1 with
      | .Ok q => Formal.Thought.Kv.append (absS pool ts) j =
          .ok (absS r.2.1 (ts.set j (nums r.2.2.pages.val)), q.val)
      | .Err e => Formal.Thought.Kv.append (absS pool ts) j = .error (absE e) ⦄ := by
  unfold thought.kv.write.append
  have hj : (absS pool ts).ts[j]? = some (nums kv.pages.val) := ht
  step with take_refines pool hfree as ⟨o, pool1, hp1⟩
  rcases hl : pool.free.val.getLast? with _ | q
  · rw [hl] at hp1
    obtain ⟨ho, hpool⟩ := hp1
    have hf : (absS pool ts).free = [] := by simp [absS, List.getLast?_eq_none_iff.mp hl]
    simp [ho, hpool, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      Formal.Thought.Kv.append, hj, hf, absE]
  · rw [hl] at hp1
    obtain ⟨ho, hf1, hr1⟩ := hp1
    simp only [ho, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
    step*
    have hq : q.val < pool.refs.length := hfree q (List.mem_of_getLast? hl)
    have hfr : (absS pool ts).free = q.val :: ((pool.free.val.dropLast).map (·.val)).reverse := by
      obtain ⟨ys, hys⟩ := List.getLast?_eq_some_iff.mp hl
      simp [absS, hys]
    simp only [Formal.Thought.Kv.append]
    rw [hj, hfr]
    simp only [absS, Except.ok.injEq, Prod.mk.injEq, and_true, Formal.Thought.Kv.St.mk.injEq]
    refine ⟨?_, ?_, ?_, ?_⟩
    · simp [alloc.vec.Vec.length, hr1]
    · funext x
      simp only [refsF, Formal.Thought.Kv.upd, hr1, List.map_set, List.getD_eq_getElem?_getD,
        List.getElem?_set, List.length_map]
      simp only [alloc.vec.Vec.length] at hq
      by_cases e : x = q.val
      · subst e; simp [hq]
      · have e' : ¬ q.val = x := fun h => e h.symm
        simp [e, e']
    · simp [hf1]
    · simp [nums, v_post]

/-- An append the Rust makes from a state the model reaches leads to a state
    the model reaches. -/
theorem append_reach {pool pool' : thought.kv.types.Pool} {kv kv' : thought.kv.types.Kv} {q : Std.U32}
    {ts : List (List Nat)} {j : Nat} (ht : ts[j]? = some (nums kv.pages.val))
    (hlen : kv.pages.val.length < Usize.max) (r : Formal.Thought.Kv.Reach (absS pool ts))
    (h : thought.kv.write.append pool kv = ok (.Ok q, pool', kv')) :
    Formal.Thought.Kv.Reach (absS pool' (ts.set j (nums kv'.pages.val))) := by
  have hs := append_refines pool kv ts j ht (free_in_pool (Formal.Thought.Kv.reach_inv r)) hlen
  rw [h] at hs
  exact Formal.Thought.Kv.Reach.append r (by simpa using hs)

#print axioms append_refines
#print axioms append_reach

end NonosExtraction.KvWrite
