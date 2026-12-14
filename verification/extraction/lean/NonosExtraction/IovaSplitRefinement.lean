/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The run search places a start exactly**, on the extracted
`split_by_start` of `src/hardware/broker/confine/run_split.rs`, as
`src/hardware/broker/confine/iova_holes.rs` calls it. `split_by_start_spec`: the call never panics and
returns an index at most the length; for runs sorted by start, every run
before the index starts below `start` and every run from it on starts at
or above.
-/

import NonosExtraction.RunSplitListRefinement
import NonosExtraction.ModHardwareBrokerConfineIovaHoles.Funs
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaSplit

theorem split_by_start_spec (runs : Slice (Std.U64 × Std.U64)) (start : Std.U64) :
    hardware.broker.confine.run_split.split_by_start runs start ⦃ k =>
      k.val ≤ runs.val.length ∧ (IovaHoles.SortedStart runs.val →
        (∀ j x, j < k.val → runs.val[j]? = some x → x.1.val < start.val) ∧
        (∀ j x, k.val ≤ j → runs.val[j]? = some x → start.val ≤ x.1.val)) ⦄ := by
  unfold hardware.broker.confine.run_split.split_by_start
    hardware.broker.confine.run_split.split_by_start_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize × Std.Usize) => st.2.val - st.1.val)
    (inv := fun (st : Std.Usize × Std.Usize) =>
      st.1.val ≤ st.2.val ∧ st.2.val ≤ runs.val.length ∧ (IovaHoles.SortedStart runs.val →
        (∀ j x, j < st.1.val → runs.val[j]? = some x → x.1.val < start.val) ∧
        (∀ j x, st.2.val ≤ j → runs.val[j]? = some x → start.val ≤ x.1.val)))
  · rintro ⟨lo, hi⟩ ⟨h1, h2, h3⟩
    simp only at h1 h2 h3
    dsimp only
    unfold hardware.broker.confine.run_split.split_by_start_loop.body
    by_cases hlt : lo < hi
    · simp only [hlt, if_true]
      step
      step
      step
      have hmid : mid.val < runs.val.length := by scalar_tac
      have hlm : lo.val ≤ mid.val ∧ mid.val < hi.val := by scalar_tac
      rcases hq : runs.val[mid.val]'hmid with ⟨p1, p2⟩
      have e1 : Slice.index_usize runs mid = ok (p1, p2) := by
        simp [Slice.index_usize, hmid, hq]
      rw [e1]; simp only [bind_tc_ok]
      have hmq : runs.val[mid.val]? = some (p1, p2) := by rw [List.getElem?_eq_getElem hmid, hq]
      change (if p1 < start then _ else _) ⦃ _ ⦄
      by_cases hp : p1 < start
      · rw [if_pos hp]
        step
        refine ⟨by scalar_tac, h2, fun hs => ⟨fun j x hj hx => ?_, (h3 hs).2⟩, by scalar_tac⟩
        have := hs j mid.val x (p1, p2) (by scalar_tac) hx hmq
        dsimp only at this; scalar_tac
      · rw [if_neg hp]; simp only [WP.spec_ok]
        refine ⟨by omega, by omega, fun hs => ⟨(h3 hs).1, fun j x hj hx => ?_⟩, by omega⟩
        have := hs mid.val j (p1, p2) x hj hmq hx
        dsimp only at this; scalar_tac
    · simp only [hlt, if_false, WP.spec_ok]
      have : lo.val = hi.val := by scalar_tac
      exact ⟨by omega, fun hs => ⟨(h3 hs).1, fun j x hj hx => (h3 hs).2 j x (by omega) hx⟩⟩
  · refine ⟨by simp, by simp, fun _ => ⟨fun j x hj => by simp at hj, fun j x hj hx => ?_⟩⟩
    simp at hj; rw [List.getElem?_eq_none (by simpa using hj)] at hx; cases hx
#print axioms split_by_start_spec

end NonosExtraction.IovaSplit
