/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Views on the extracted IPC state of `src/capabilities/core/ipc`: the table a
thread acts on (`spaceV`), whether it runs (`runB`), an object queue index
(`ixV`), the endpoint behind a handle (`endpoint_spec`) and the receiver at
the head of a queue (`peek_spec`), each the value the extracted function
returns.
-/

import NonosExtraction.CapCoreReachRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

abbrev Ipc := capabilities.core.ipc.types.Ipc
abbrev TSt := capabilities.core.ipc.types.TState

/-- The table thread `t` acts on, `NO_TABLE` past the end. -/
def spaceV (ipc : Ipc) (t : Std.U32) : Std.U32 :=
  (ipc.space.val[t.val]?).getD capabilities.core.ipc.types.NO_TABLE

theorem space_of_spec (ipc : Ipc) (t : Std.U32) :
    capabilities.core.ipc.types.Ipc.space_of ipc t = ok (spaceV ipc t) := by
  unfold capabilities.core.ipc.types.Ipc.space_of spaceV
  simp only [lift, bind_tc_ok, alloc.vec.Vec.deref, core.slice.Slice.get,
    core.slice.index.Usize.get, core.option.OptionShared0T.copied]
  simp [core.option.Option.unwrap_or]
  cases ipc.space.val[t.val]? <;> rfl

/-- Thread `p` is running. -/
def runB (ipc : Ipc) (p : Std.U32) : Bool :=
  match ipc.th.val[p.val]? with | some .Running => true | _ => false

theorem tstate_eq_running (x : TSt) :
    capabilities.core.ipc.types.TState.Insts.CoreCmpPartialEqTState.eq x .Running =
      ok (match x with | .Running => true | _ => false) := by
  cases x <;> simp [capabilities.core.ipc.types.TState.Insts.CoreCmpPartialEqTState.eq,
    capabilities.core.ipc.types.TState.read_discriminant]

theorem running_spec (ipc : Ipc) (p : Std.U32) :
    capabilities.core.ipc.types.Ipc.running ipc p = ok (runB ipc p) := by
  unfold capabilities.core.ipc.types.Ipc.running runB
  simp only [lift, bind_tc_ok]
  split
  · rename_i h
    have hl : p.val < ipc.th.length := by
      have : (UScalar.cast .Usize p).val < ipc.th.length := by simpa using h
      rwa [cast_u32_usize] at this
    simp only [alloc.vec.Vec.index_slice_index]
    obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists
      (alloc.vec.Vec.index_usize_spec ipc.th (UScalar.cast .Usize p) (by rw [cast_u32_usize]; exact hl))
    rw [hx]; simp only [bind_tc_ok, tstate_eq_running]
    rw [List.getElem?_eq_getElem hl, hv]; simp only [cast_u32_usize]
    cases (↑ipc.th : List TSt)[p.val] <;> rfl
  · rename_i h
    have hl : ¬ p.val < ipc.th.length := by
      intro hl; apply h
      have : (UScalar.cast .Usize p).val < ipc.th.length := by rw [cast_u32_usize]; exact hl
      simpa using this
    rw [List.getElem?_eq_none (by simpa using hl)]

/-the index of - Object `o` into the queues: its low 16 bits. -/
def ixV (o : Std.U64) : Std.Usize := UScalar.cast .Usize (o &&& 65535#u64)

theorem ix_spec (o : Std.U64) : capabilities.core.ipc.types.ix o = ok (ixV o) := by
  unfold capabilities.core.ipc.types.ix capabilities.core.ipc.types.OBJ_INDEX_BITS ixV
  rfl

theorem right_send : capabilities.core.ipc.types.RIGHT_SEND = ok 1#u16 := by
  unfold capabilities.core.ipc.types.RIGHT_SEND; rfl

theorem right_grant : capabilities.core.ipc.types.RIGHT_GRANT = ok 4#u16 := by
  unfold capabilities.core.ipc.types.RIGHT_GRANT; rfl

/-- **The endpoint behind a handle**: on `Ok k`, the table of the caller is live,
    the caller runs, `k` is the capability at the handle, an endpoint with a
    queue, holding `right`. -/
theorem endpoint_spec (t : Tables) (ipc : Ipc) (c h : Std.U32) (right : Std.U16) :
    capabilities.core.ipc.meet.endpoint t ipc c h right ⦃ r => ∀ k, r = .Ok k →
      liveB t (spaceV ipc c) = true ∧ runB ipc c = true ∧
      cell t ⟨spaceV ipc c, h⟩ = some k ∧ k.kind = capabilities.core.types.KIND_ENDPOINT ∧
      (ixV k.object).val < ipc.queues.length ∧ (k.rights &&& right) ≠ 0#u16 ⦄ := by
  unfold capabilities.core.ipc.meet.endpoint
  simp only [space_of_spec, live_spec, running_spec, handle_ok_spec, get_spec, ix_spec,
    bind_tc_ok, lift]
  split
  · rename_i hl
    split
    · rename_i hr
      split
      · split
        · simp
        · rename_i k hk
          split
          · simp
          · rename_i hkind
            split
            · simp
            · rename_i hq
              split
              · simp
              · rename_i hz
                simp only [WP.spec_ok]
                intro k' e; cases e
                refine ⟨hl, hr, hk, ?_, ?_, hz⟩
                · have := hkind; simp at this; exact UScalar.eq_of_val_eq this
                · have : ¬ ipc.queues.len ≤ ixV k.object := by simpa using hq
                  simp only [UScalar.le_equiv, not_le] at this
                  simpa using this
      · simp
    · simp
  · simp

/-- The thread at the head of the queue of object `o`. -/
def headV (ipc : Ipc) (o : Std.U64) : Option Std.U32 :=
  (ipc.queues.val[(ixV o).val]?).bind (·.head)

/-- **The receiver at the head of a queue**, with the slot it named. -/
theorem peek_spec (ipc : Ipc) (o : Std.U64) (hq : (ixV o).val < ipc.queues.length)
    (hin : ∀ x, headV ipc o = some x → x.val < ipc.th.length) :
    capabilities.core.ipc.meet.peek_receiver ipc o ⦃ r => ∀ x l, r = some (x, l) →
      headV ipc o = some x ∧ ∃ e h, ipc.th.val[x.val]? = some (.RecvBlocked e h l) ⦄ := by
  unfold capabilities.core.ipc.meet.peek_receiver
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index]
  obtain ⟨q, hqx, hqv⟩ := WP.spec_imp_exists (alloc.vec.Vec.index_usize_spec ipc.queues _ hq)
  rw [hqx]; simp only [bind_tc_ok, core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have hhead : headV ipc o = q.head := by
    unfold headV; rw [List.getElem?_eq_getElem hq, hqv]; rfl
  cases e : q.head with
  | none =>
    simp only [bind_tc_ok,
      core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual,
      WP.spec_ok]
    intro x l h; cases h
  | some r =>
    have hr : r.val < ipc.th.length := hin r (by rw [hhead, e])
    simp only [bind_tc_ok, lift]
    obtain ⟨y, hyx, hyv⟩ := WP.spec_imp_exists (alloc.vec.Vec.index_usize_spec ipc.th
      (UScalar.cast .Usize r) (by rw [cast_u32_usize]; exact hr))
    rw [hyx]; simp only [bind_tc_ok]
    have hy : ipc.th.val[r.val]? = some y := by
      rw [List.getElem?_eq_getElem hr, hyv]; simp
    cases y with
    | RecvBlocked e' h' l' =>
      simp only
      split
      · simp only [WP.spec_ok]
        intro x l h; cases h
        exact ⟨by rw [hhead, e], e', h', hy⟩
      · simp only [WP.spec_ok]; intro x l h; cases h
    | _ => simp only [WP.spec_ok]; intro x l h; cases h


end NonosExtraction.CapCoreView
