/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The pool of src/thought/kv as the model reads it (TH-6, F-14).**
`absS` is the pool with the thoughts as `Formal.Thought.Kv.St`: the share
counts, 0 outside the pool, and the free list head first, the Vec reversed
(the Rust pops at the end). `shares_refines`: `Pool::shares` is the model
`shares`. `take_refines`: `take` pops the last free page and counts it once,
or changes nothing when there is none.
-/

import NonosExtraction.ModThoughtKvWrite.Funs
import Formal.Thought.KvRun

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_write

set_option linter.hashCommand false

namespace NonosExtraction.KvWrite

abbrev nums (l : List Std.U32) : List Nat := l.map (·.val)

/-- The share count of each page as the model reads it, 0 outside the pool. -/
def refsF (pool : thought.kv.types.Pool) : Nat → Nat :=
  fun p => (pool.refs.val.map (·.val)).getD p 0

/-- The pool with the thoughts `ts` as the model state. The free list is
    written head first, so it is the Vec reversed. -/
def absS (pool : thought.kv.types.Pool) (ts : List (List Nat)) : Formal.Thought.Kv.St :=
  ⟨pool.refs.length, refsF pool, (pool.free.val.map (·.val)).reverse, ts⟩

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

theorem take_refines (pool : thought.kv.types.Pool)
    (hfree : ∀ q ∈ pool.free.val, q.val < pool.refs.length) :
    thought.kv.write.take pool ⦃ r => match pool.free.val.getLast? with
      | none => r.1 = none ∧ r.2 = pool
      | some q => r.1 = some q ∧ r.2.free.val = pool.free.val.dropLast ∧
          r.2.refs.val = pool.refs.val.set q.val 1#u16 ⦄ := by
  unfold thought.kv.write.take
  simp only [alloc.vec.Vec.pop]
  rcases hl : pool.free.val.getLast? with _ | q
  · simp [core.option.Option.Insts.CoreOpsTry_traitTry.branch,
      core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
  · have hq := hfree q (List.mem_of_getLast? hl)
    simp only [core.option.Option.Insts.CoreOpsTry_traitTry.branch, bind_tc_ok]
    step*
    have e : (UScalar.cast .Usize q).val = q.val := by scalar_tac
    simp [__post2, i_post, e]

def absW : thought.kv.write.Write → Formal.Thought.Kv.W
  | .InPlace p => .inPlace p.val
  | .Copy p q => .copy p.val q.val

def absE : thought.kv.types.KvError → Formal.Thought.Kv.Err
  | .Full => .full
  | .Shared => .shared
  | .Past => .past
#print axioms shares_refines
#print axioms take_refines

end NonosExtraction.KvWrite
