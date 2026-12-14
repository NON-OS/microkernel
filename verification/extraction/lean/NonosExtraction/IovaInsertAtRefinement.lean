/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Inserting a run moves the tail up one place, as `Vec::insert` does**,
on `insert_at` of `src/hardware/broker/confine/run_insert.rs` as the
extraction of `iova_holes.rs` reaches it. The loop is read as the
model of `push`, `index` and `index_mut`, not of `Vec::insert`.
`insert_at_loop_spec`: from the list with the run at `j`, the swap loop
ends with the run at `at`. `insert_at_spec`: for `at` at most the length,
and a length below `usize::MAX`, the call returns the list with the run
inserted at `at`, every run after it one place up. `insert_at_past_end`: for
`at` past the length the call fails, where `Vec::insert` panics.
-/

import NonosExtraction.RunInsertListRefinement
import NonosExtraction.ModHardwareBrokerConfineIovaHoles.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
open NonosExtraction.RunInsert

set_option linter.hashCommand false

namespace NonosExtraction.IovaInsertAt

theorem insert_at_loop_spec (runs : alloc.vec.Vec (Std.U64 × Std.U64)) (at1 : Std.Usize)
    (x : Std.U64 × Std.U64) (r : alloc.vec.Vec (Std.U64 × Std.U64)) (j : Std.Usize)
    (hj : at1.val ≤ j.val) (hjl : j.val ≤ runs.val.length) (hr : r.val = runs.val.insertIdx j.val x) :
    hardware.broker.confine.run_insert.insert_at_loop r at1 j ⦃ v => v.val = runs.val.insertIdx at1.val x ⦄ := by
  unfold hardware.broker.confine.run_insert.insert_at_loop
  apply loop.spec_decr_nat
    (measure := fun (st : alloc.vec.Vec (Std.U64 × Std.U64) × Std.Usize) => st.2.val)
    (inv := fun (st : alloc.vec.Vec (Std.U64 × Std.U64) × Std.Usize) =>
      at1.val ≤ st.2.val ∧ st.2.val ≤ runs.val.length ∧ st.1.val = runs.val.insertIdx st.2.val x)
  · rintro ⟨⟨ql, hq⟩, k⟩ ⟨h1, h2, h3⟩
    simp only at h1 h2 h3
    subst h3
    dsimp only
    unfold hardware.broker.confine.run_insert.insert_at_loop.body
    have hlen : (runs.val.insertIdx k.val x).length = runs.val.length + 1 := by
      rw [List.length_insertIdx]; simp; omega
    by_cases hk : k > at1
    · simp only [hk, if_true]
      step*
      all_goals subst_vars
      · simp only [alloc.vec.Vec.set_length, alloc.vec.Vec.length, hlen]; scalar_tac
      · have hk0 : 0 < k.val := by scalar_tac
        refine ⟨by scalar_tac, by scalar_tac, ?_, by scalar_tac⟩
        simp only [alloc.vec.Vec.set_val_eq, i_post1]
        rw [List.getElem_insertIdx_self, List.getElem_insertIdx_of_lt (by omega)]
        exact insertIdx_swap runs.val x k.val hk0 h2
    · simp only [hk, if_false]
      have : k.val = at1.val := by scalar_tac
      simp only [WP.spec_ok]; rw [this]
  · exact ⟨hj, hjl, hr⟩

theorem insert_at_spec (runs : alloc.vec.Vec (Std.U64 × Std.U64)) (at1 : Std.Usize)
    (x : Std.U64 × Std.U64) (hat : at1.val ≤ runs.val.length) (hroom : runs.val.length < Usize.max) :
    hardware.broker.confine.run_insert.insert_at runs at1 x ⦃ v => v.val = runs.val.insertIdx at1.val x ⦄ := by
  unfold hardware.broker.confine.run_insert.insert_at
  step*
  apply insert_at_loop_spec runs at1 x _ _ (by scalar_tac) (by scalar_tac)
  simp_all [List.insertIdx_length_self]

theorem insert_at_past_end (runs : alloc.vec.Vec (Std.U64 × Std.U64)) (at1 : Std.Usize)
    (x : Std.U64 × Std.U64) (h : runs.val.length < at1.val) :
    hardware.broker.confine.run_insert.insert_at runs at1 x = fail .assertionFailure := by
  unfold hardware.broker.confine.run_insert.insert_at
  have hl := alloc.vec.Vec.len_val runs
  have hn : ¬ at1 ≤ alloc.vec.Vec.len runs := by intro h'; scalar_tac
  simp [massert, hn]

#print axioms insert_at_loop_spec
#print axioms insert_at_spec
#print axioms insert_at_past_end

end NonosExtraction.IovaInsertAt
