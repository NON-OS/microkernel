/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Moving a run down one place in a list is inserting it one index lower.**
The list step behind `insert_at` of `src/hardware/broker/confine/run_insert.rs`.
`insertIdx_swap`: in a list with `x` inserted at `j`, writing `x` at
`j - 1` and the old element `j - 1` at `j` gives the list with `x` inserted
at `j - 1`. Shared by the IOVA holes and the user DMA window, whose
extractions cannot be imported together.
-/

import Aeneas

namespace NonosExtraction.RunInsert

theorem insertIdx_swap {α : Type} (l : List α) (x : α) (j : Nat) (hj : 0 < j) (hjl : j ≤ l.length) :
    ((l.insertIdx j x).set (j - 1) x).set j (l[j - 1]'(by omega)) = l.insertIdx (j - 1) x := by
  apply List.ext_getElem
  · simp [List.length_insertIdx, hjl, show j - 1 ≤ l.length by omega]
  · intro n h1 h2
    have hl2 : n < l.length + 1 := by simp [List.length_insertIdx, show j - 1 ≤ l.length by omega] at h2; omega
    simp only [List.getElem_set, List.getElem_insertIdx]
    split_ifs <;> first | rfl | (congr 1; omega)

end NonosExtraction.RunInsert
