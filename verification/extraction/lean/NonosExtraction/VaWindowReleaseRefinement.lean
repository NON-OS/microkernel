/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Releasing a range of the user DMA window frees exactly that range**: the
extracted `VaWindow::release` of `src/hardware/broker/va_window.rs`.
`release_spec`: for well formed free ranges and a range whose end fits in
64 bits, the call never panics, leaves `end` unchanged, never raises
`top`, keeps the free ranges well formed, and an address is free
afterwards, in a free range or at or above `top`, exactly when it was free
before or lies in the range. The range is inserted where
`partition_point` places it, merged with its neighbours when they touch,
and when the last free range then ends at `top`, `top` drops to its start.
Hypotheses: `partition_point` returns an index at most the length, and the
list is shorter than `Usize.max`.
-/

import NonosExtraction.VaWindowInsertAtRefinement
import NonosExtraction.VaWindowMergeNextRefinement
import NonosExtraction.VaWindowMergePrevRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem release_spec (w : hardware.broker.va_window.VaWindow) (start bytes : Std.U64)
    (at1 : Std.Usize) (hwf : Wf w.free.val) (hfit : start.val + bytes.val ≤ U64.max)
    (hpp : core.slice.Slice.partition_point
      hardware.broker.va_window.VaWindow.release.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
      (alloc.vec.Vec.deref w.free) start = ok at1)
    (hat : at1.val ≤ w.free.val.length) (hroom : w.free.val.length < Usize.max) :
    w.release start bytes ⦃ r =>
      r.end = w.end ∧ r.top.val ≤ w.top.val ∧ Wf r.free.val ∧
        ∀ a, (Cov r.free.val a ∨ r.top.val ≤ a) ↔
          (Cov w.free.val a ∨ w.top.val ≤ a) ∨ (start.val ≤ a ∧ a < start.val + bytes.val) ⦄ := by
  unfold hardware.broker.va_window.VaWindow.release
  step
  simp only [hpp, bind_tc_ok]
  step with VaWindowInsertAt.insert_at_spec
  step
  have hlen : v.val.length = w.free.val.length + 1 := by
    rw [v_post, List.length_insertIdx]; simp; omega
  have hat1 : at1.val < v.val.length := by omega
  have hx : v.val[at1.val]'hat1 = (start, end1) := by
    simp only [v_post]; exact List.getElem_insertIdx_self _
  have hW : Wf v.val := by rw [v_post]; exact wf_insertIdx _ _ _ hat hwf (by scalar_tac)
  have hC : ∀ a, Cov v.val a ↔ Cov w.free.val a ∨ (start.val ≤ a ∧ a < start.val + bytes.val) := by
    intro a; rw [v_post, cov_insertIdx _ _ _ hat, end1_post]
  refine WP.spec_bind (va_merge_next_spec v at1 i start end1 _ hW hC hat1 hx i_post) ?_
  rintro v1 ⟨h1, hW1, hC1, hs1, -⟩
  refine WP.spec_bind (va_merge_prev_spec v1 at1 start _ hW1 hC1 h1 hs1) ?_
  rintro v2 ⟨hW2, hC2, -⟩
  have hkeep : ∀ a, (Cov v2.val a ∨ w.top.val ≤ a) ↔
      (Cov w.free.val a ∨ w.top.val ≤ a) ∨ (start.val ≤ a ∧ a < start.val + bytes.val) := by
    intro a; rw [hC2]; tauto
  cases hg : v2.val.getLast? with
  | none =>
    simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and]
    exact ⟨hW2, hkeep⟩
  | some p =>
    obtain ⟨s, e⟩ := p
    by_cases het : e = w.top
    · subst het
      have hse : s.val ≤ w.top.val := hW2 (s, w.top) (List.mem_of_getLast? hg)
      simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and,
        alloc.vec.Vec.pop, core.option.Option.map_or,
        hardware.broker.va_window.VaWindow.release.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once,
        hardware.broker.va_window.VaWindow.release.closure_2.Insts.CoreOpsFunctionFnOnceTuplePairU64U64U64.call_once]
      refine ⟨hse, fun h hm => hW2 h (List.dropLast_subset _ hm), fun a => ?_⟩
      rw [or_comm, cov_pop _ s w.top hg hse a, or_comm]
      exact hkeep a
    · have hv : e.val ≠ w.top.val := fun hv => het (UScalar.eq_of_val_eq hv)
      simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, core.option.Option.is_some_and,
        hardware.broker.va_window.VaWindow.release.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedPairU64U64Bool.call_once, hv]
      exact ⟨hW2, hkeep⟩

#print axioms release_spec

end NonosExtraction.IovaHoles
