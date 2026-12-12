/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The pool of src/thought/kv as the model reads it, for free.rs (TH-6, F-14).**
`absS` as in KvWriteBaseRefinement, over the types of the free crate.
`drop_append`: the model loop of free.rs over one more page is one more
step. `RInv`: after `k` pages, the counts and free list are what the model
loop leaves after the first `k`.
-/

import NonosExtraction.ModThoughtKvFree.Funs
import Formal.Thought.KvRun

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_free

set_option linter.hashCommand false

namespace NonosExtraction.KvFree

abbrev nums (l : List Std.U32) : List Nat := l.map (·.val)

/-- The share count of each page as the model reads it, 0 outside the pool. -/
def refsF (pool : thought.kv.types.Pool) : Nat → Nat :=
  fun p => (pool.refs.val.map (·.val)).getD p 0

/-- The pool with the thoughts `ts` as the model state, the free list head first. -/
def absS (pool : thought.kv.types.Pool) (ts : List (List Nat)) : Formal.Thought.Kv.St :=
  ⟨pool.refs.length, refsF pool, (pool.free.val.map (·.val)).reverse, ts⟩

theorem drop_append (n : Nat) (p : Nat) : ∀ (l : List Nat) (rf : (Nat → Nat) × List Nat),
    Formal.Thought.Kv.drop n rf (l ++ [p]) = Formal.Thought.Kv.drop n (Formal.Thought.Kv.drop n rf l) [p]
  | [], rf => rfl
  | x :: l, (r, f) => by
    simp only [List.cons_append, Formal.Thought.Kv.drop]
    split <;> exact drop_append n p l _

/-- After `k` pages: the counts and free list the model drop leaves. -/
def RInv (pool : thought.kv.types.Pool) (kv : thought.kv.types.Kv)
    (x : thought.kv.types.Pool × Std.Usize) : Prop :=
  x.2.val ≤ kv.pages.length ∧ x.1.refs.length = pool.refs.length ∧
  x.1.free.length ≤ pool.free.length + x.2.val ∧
  (refsF x.1, (nums x.1.free.val).reverse) =
    Formal.Thought.Kv.drop pool.refs.length (refsF pool, (nums pool.free.val).reverse)
      (nums (kv.pages.val.take x.2.val))

end NonosExtraction.KvFree
