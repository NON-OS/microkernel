/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**A write to a thought page in src/thought/kv/write.rs is the model (TH-6, F-14).**
`write_refines`: for any pool and any thought `j` whose pages are `kv`, the
extracted `write` has the outcome the model `write` has, and on success
leaves the pool and the pages the model leaves. Its one premise is that every
free page is inside the pool, which `Inv` (free_iff) gives. So
write_isolated holds of the Rust (KvIsolateRefinement).
-/

import NonosExtraction.KvWriteBaseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_write

set_option linter.hashCommand false

namespace NonosExtraction.KvWrite

/-- write.rs does what the model write does to thought `j`, whose pages are
    `kv`: the same outcome, and on success the same pool and pages. -/
theorem write_refines (pool : thought.kv.types.Pool) (kv : thought.kv.types.Kv) (i : Std.Usize)
    (ts : List (List Nat)) (j : Nat) (ht : ts[j]? = some (nums kv.pages.val))
    (hfree : ∀ q ∈ pool.free.val, q.val < pool.refs.length) :
    thought.kv.write.write pool kv i ⦃ r => match r.1 with
      | .Ok w => Formal.Thought.Kv.write (absS pool ts) j i.val =
          .ok (absS r.2.1 (ts.set j (nums r.2.2.pages.val)), absW w)
      | .Err e => Formal.Thought.Kv.write (absS pool ts) j i.val = .error (absE e) ⦄ := by
  unfold thought.kv.write.write
  have hj : (absS pool ts).ts[j]? = some (nums kv.pages.val) := ht
  dsimp only
  by_cases hi : i ≥ kv.pages.len
  · simp only [hi, if_true, WP.spec_ok, Formal.Thought.Kv.write, hj, absE]
    rw [List.getElem?_eq_none (by simp [nums]; scalar_tac)]
  · simp only [hi, if_false]
    step*
    have htp : (nums kv.pages.val)[i.val]? = some p.val := by
      rw [List.getElem?_map, List.getElem?_eq_getElem (by scalar_tac), p_post]; rfl
    step with shares_refines pool ts p as ⟨v, hv⟩
    have hset : ts.set j (nums kv.pages.val) = ts := by
      apply List.ext_getElem?; intro k; rw [List.getElem?_set]
      by_cases e : j = k
      · subst e; simp [(List.getElem?_eq_some_iff.mp ht).1, (List.getElem?_eq_some_iff.mp ht).2]
      · simp [e]
    by_cases hv1 : v ≤ 1#u16
    · have hv1' : Formal.Thought.Kv.shares (absS pool ts) p.val ≤ 1 := by scalar_tac
      simp only [hv1, if_true, WP.spec_ok, Formal.Thought.Kv.write, hj, htp, hv1', hset, absW]
    · have hv1' : ¬ Formal.Thought.Kv.shares (absS pool ts) p.val ≤ 1 := by scalar_tac
      simp only [hv1, if_false]
      step with take_refines pool hfree as ⟨o, pool1, hp1⟩
      rcases hl : pool.free.val.getLast? with _ | q
      · rw [hl] at hp1
        obtain ⟨ho, hpool⟩ := hp1
        simp only [ho, hpool]
        have hf : (absS pool ts).free = [] := by
          simp [absS, List.getLast?_eq_none_iff.mp hl]
        simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
          core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
          Formal.Thought.Kv.write, hj, htp, hv1', hf, absE]
      · rw [hl] at hp1
        obtain ⟨ho, hf1, hr1⟩ := hp1
        simp only [ho, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
        have hpn : p.val < pool.refs.length := by
          by_contra c
          simp only [Formal.Thought.Kv.shares, absS, alloc.vec.Vec.length] at hv1'
          rw [if_neg c] at hv1'; omega
        have hpe : (UScalar.cast .Usize p).val = p.val := by scalar_tac
        have hl1 : pool1.refs.length = pool.refs.length := by
          simp only [alloc.vec.Vec.length, hr1, List.length_set]
        have hp2 : 2 ≤ (pool.refs.val[p.val]'hpn).val := by
          have := hv1'
          simp only [Formal.Thought.Kv.shares, absS, refsF, alloc.vec.Vec.length] at this
          rw [if_pos hpn, List.getD_eq_getElem?_getD, List.getElem?_map,
            List.getElem?_eq_getElem hpn] at this
          simp at this; omega
        have hi4 : ∀ h, 1 ≤ ((pool1.refs.val)[p.val]'h).val := by
          intro h
          simp only [hr1, List.getElem_set]
          split
          · simp
          · omega
        step*
        have hfr : (absS pool ts).free = q.val :: ((pool.free.val.dropLast).map (·.val)).reverse := by
          obtain ⟨ys, hys⟩ := List.getLast?_eq_some_iff.mp hl
          simp [absS, hys]
        simp only [Formal.Thought.Kv.write, hj, htp, if_neg hv1', hfr, absW]
        rw [__post2, i4_post2]
        simp only [absS, Except.ok.injEq, Prod.mk.injEq, and_true, Formal.Thought.Kv.St.mk.injEq]
        refine ⟨?_, ?_, ?_, ?_⟩
        · simp only [alloc.vec.Vec.length] at hl1 ⊢; simp [hl1]
        · funext x
          have hs : (pool1.refs.set i3 i5).val = (pool.refs.val.set q.val 1#u16).set p.val i5 := by
            simp [hr1, i3_post, hpe]
          simp only [refsF, Formal.Thought.Kv.upd, hs, List.map_set, List.getD_eq_getElem?_getD,
            List.getElem?_set, List.length_map, List.length_set]
          have hq : q.val < pool.refs.length := hfree q (List.mem_of_getLast? hl)
          have hi5 : i5.val = (if p.val = q.val then 1 else (pool.refs.val[p.val]'hpn).val) - 1 := by
            rw [i5_post1, i4_post1]
            simp only [hr1, i3_post, hpe, List.getElem_set]
            by_cases e : p.val = q.val
            · simp [e]
            · have e' : ¬ q.val = p.val := fun h => e h.symm
              simp [e, e']
          simp only [alloc.vec.Vec.length] at hq hpn
          by_cases ep : x = p.val
          · subst ep
            rw [List.getElem?_map, List.getElem?_eq_getElem hpn] at *
            simp [hpn, hi5]
          · have ep' : ¬ p.val = x := fun h => ep h.symm
            by_cases eq : x = q.val
            · subst eq; simp [ep, ep', hq]
            · have eq' : ¬ q.val = x := fun h => eq h.symm
              simp [ep, ep', eq, eq']
        · simp [hf1]
        · simp [nums, List.map_set]

end NonosExtraction.KvWrite
