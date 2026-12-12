/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**A release in src/thought/kv/free.rs keeps the model reach (TH-6, F-14).**
`release_reach`: a release the Rust makes from a state the model reaches
leads to a state the model reaches, so with fork_reach, append_reach and
write_reach every Rust call keeps the pool among the states the model
proves isolated and leak free.
-/

import NonosExtraction.KvReleaseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_kv_free

set_option linter.hashCommand false

namespace NonosExtraction.KvFree

theorem release_reach {pool pool' : thought.kv.types.Pool} {kv : thought.kv.types.Kv}
    {ts : List (List Nat)} {j : Nat} (ht : ts[j]? = some (nums kv.pages.val))
    (hroom : pool.free.length + kv.pages.length < Usize.max)
    (r : Formal.Thought.Kv.Reach (absS pool ts)) (h : thought.kv.free.release pool kv = ok pool') :
    Formal.Thought.Kv.Reach (absS pool' (ts.eraseIdx j)) := by
  have hs := release_refines pool kv ts j ht hroom
  rw [h] at hs
  exact Formal.Thought.Kv.Reach.release r (by simpa using hs)

#print axioms release_reach

end NonosExtraction.KvFree
