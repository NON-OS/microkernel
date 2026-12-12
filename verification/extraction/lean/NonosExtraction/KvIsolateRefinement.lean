/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**Fork isolation holds of src/thought/kv/write.rs (TH-6, F-14).**
`write_isolated_rust`: from any pool and thoughts the model can reach, a
write by thought `j` that succeeds leaves every other thought as it was, and
the page the write goes to (in place, or the fresh page of a copy) is named
by no other thought, so no other thought sees the write. It is
`Formal.Thought.Kv.reach_isolated` carried to the Rust by `write_refines`.
-/

import NonosExtraction.KvWriteRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_write

set_option linter.hashCommand false

namespace NonosExtraction.KvWrite

/-- In a state the invariant holds of, every free page is inside the pool. -/
theorem free_in_pool {pool : thought.kv.types.Pool} {ts : List (List Nat)}
    (I : Formal.Thought.Kv.Inv (absS pool ts)) : ∀ q ∈ pool.free.val, q.val < pool.refs.length := by
  intro q hq
  have : q.val ∈ (absS pool ts).free := by simp [absS]; exact hq
  exact ((I.free_iff _).mp this).1

theorem write_isolated_rust {pool pool' : thought.kv.types.Pool} {kv kv' : thought.kv.types.Kv}
    {i : Std.Usize} {w : thought.kv.write.Write} {ts : List (List Nat)} {j : Nat}
    (ht : ts[j]? = some (nums kv.pages.val)) (r : Formal.Thought.Kv.Reach (absS pool ts))
    (h : thought.kv.write.write pool kv i = ok (.Ok w, pool', kv')) :
    (∀ k, k ≠ j → (ts.set j (nums kv'.pages.val))[k]? = ts[k]?) ∧
    ∀ k, k ≠ j → ∀ b, ts[k]? = some b → (absW w).dst ∉ b := by
  have hs := write_refines pool kv i ts j ht (free_in_pool (Formal.Thought.Kv.reach_inv r))
  rw [h] at hs
  have e : Formal.Thought.Kv.write (absS pool ts) j i.val =
      .ok (absS pool' (ts.set j (nums kv'.pages.val)), absW w) := by simpa using hs
  have iso := Formal.Thought.Kv.write_isolated (Formal.Thought.Kv.reach_inv r) e
  refine ⟨fun k hk => iso.1 k hk, fun k hk b hb => ?_⟩
  exact iso.2.1 k hk b (by rw [iso.1 k hk]; exact hb)

/-- A write the Rust makes from a state the model reaches leads to a state the
    model reaches. -/
theorem write_reach {pool pool' : thought.kv.types.Pool} {kv kv' : thought.kv.types.Kv}
    {i : Std.Usize} {w : thought.kv.write.Write} {ts : List (List Nat)} {j : Nat}
    (ht : ts[j]? = some (nums kv.pages.val)) (r : Formal.Thought.Kv.Reach (absS pool ts))
    (h : thought.kv.write.write pool kv i = ok (.Ok w, pool', kv')) :
    Formal.Thought.Kv.Reach (absS pool' (ts.set j (nums kv'.pages.val))) := by
  have hs := write_refines pool kv i ts j ht (free_in_pool (Formal.Thought.Kv.reach_inv r))
  rw [h] at hs
  exact Formal.Thought.Kv.Reach.write r (by simpa using hs)

#print axioms write_refines
#print axioms write_isolated_rust
#print axioms write_reach

end NonosExtraction.KvWrite
