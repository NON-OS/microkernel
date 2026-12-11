/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**`Runs::add` keeps the length within `ROOM` (E3).** A run is appended only
when the slot at `len` exists in the 128-entry array, so `len` never passes
128, and every table built by `add` from `EMPTY` meets the bound under which
`touches_is_overlap` and `covers_is_containment` are proved.
-/

import NonosExtraction.UsableRunsRefinement

open Aeneas Aeneas.Std Result
open nonos_m_memory_phys_usable_runs

set_option linter.hashCommand false

namespace NonosExtraction.UsableRuns


theorem add1_val {x z : Std.Usize} (h : x + 1#usize = ok z) : z.val = x.val + 1 := by
  have := UScalar.add_equiv x 1#usize
  rw [h] at this
  simpa using this.2.1

theorem arr_bound {a : Std.Array (Std.U64 × Std.U64) 128#usize} {k : Nat} {v : Std.U64 × Std.U64}
    (hv : (a.val)[k]? = some v) : k < 128 := by
  have h1 := (List.getElem?_eq_some_iff.1 hv).1
  have h2 : a.val.length = 128 := a.property
  omega

/-- **`add` keeps the table within its room.** -/
theorem add_len (r r' : memory.phys.usable_runs.Runs) (s e : Std.U64) (hl : r.len.val ≤ 128)
    (h : memory.phys.usable_runs.Runs.add r s e = ok r') : r'.len.val ≤ 128 := by
  unfold memory.phys.usable_runs.Runs.add at h
  split at h
  · cases h; exact hl
  simp [core.slice.Slice.last_mut, core.slice.Slice.get_mut, lift, Array.to_slice_mut] at h
  rcases hi : core.array.Array.index_mut
            (core.ops.index.IndexMutSlice (core.slice.index.SliceIndexRangeToUsizeSlice (U64 × U64))) r.runs
            { «end» := r.len } with ⟨sl, back⟩ | _ | _
  all_goals simp only [hi, bind_tc_ok, bind_tc_fail, bind_tc_div] at h
  all_goals try (cases h)
  simp at h
  rcases hg : (sl.val).getLast? with _ | ⟨i, i1⟩
  all_goals simp only [hg] at h
  all_goals try (by_cases hs : s.val ≤ i1.val <;> simp only [hs, if_true, if_false, ite_true, ite_false] at h)
  repeat' split at h
  all_goals first
    | (cases h; simpa using hl)
    | (rename_i hv
       rcases hz : r.len + 1#usize with z | _ | _ <;> simp [hz] at h
       all_goals (try split at h)
       all_goals (cases h <;> first | simpa using hl | (have := arr_bound hv; simp only [add1_val hz] <;> omega)))

/-- Every table that a sequence of `add`s builds from one within the room
    stays within it. -/
theorem adds_len : ∀ (rs : List (Std.U64 × Std.U64)) (r r' : memory.phys.usable_runs.Runs),
    r.len.val ≤ 128 →
    rs.foldlM (fun acc p => memory.phys.usable_runs.Runs.add acc p.1 p.2) r = ok r' →
    r'.len.val ≤ 128
  | [], r, r', hl, h => by
    simp only [List.foldlM_nil] at h
    cases h; exact hl
  | p :: ps, r, r', hl, h => by
    simp only [List.foldlM_cons] at h
    rcases e : memory.phys.usable_runs.Runs.add r p.1 p.2 with m | _ | _ <;> simp [e] at h
    exact adds_len ps m r' (add_len r m p.1 p.2 hl e) h

#print axioms add_len
#print axioms adds_len

end NonosExtraction.UsableRuns
