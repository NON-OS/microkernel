/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread joining refines `Formal.Cap.Step.threadJoin`**, on the extracted
code of `src/capabilities/core/member.rs` (`join`, with `Held`). A join that
the opener of the table asks for, of a thread not yet a member, leaves the
abstract state `threadJoinPost`: the thread acts on the table of the process,
runs, and holds no delivery, owed reply or waited bits. Any other join leaves
`Held` as it was. The clock does not move.

`Ipc::reach` grows the per-thread vectors to the thread; the entries it adds
read as the base reads past the vectors (`hpast`): running, no table
(`spaceAbs`), nothing delivered or owed. The bits a wait took are ghost state
of the base, written only by the wait refinement; `joinBase` clears them for
the joining thread. The kernel checks neither that the thread is `Fresh` nor
that the process `Acts`; both are premises. The statement is about a join that
returns: whether it can fail is a separate question. `Held` holds `Waits`,
whose maps are Aeneas opaque `BTreeMap` type (verification/assumptions/
lean-axioms-library.md); `join` reads neither map.
-/

import NonosExtraction.CapCoreThreadVecRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
namespace NonosExtraction.CapCoreView

abbrev Held := capabilities.core.life.Held

theorem owned_live (h : Held) (g : Std.U32) (k : Std.Usize)
    (e : capabilities.core.life.Held.owned h g k = ok true) : liveB h.tables g = true := by
  unfold capabilities.core.life.Held.owned at e
  simp only [lift, bind_tc_ok] at e
  split at e
  · rename_i hlt
    have hl : g.val < h.tables.val.length := by scalar_tac
    simp only [alloc.vec.Vec.index_slice_index] at e
    rw [iu_eq _ _ (by rw [cast_u32_usize]; exact hl)] at e
    simp only [bind_tc_ok] at e
    split at e
    · rename_i hv; unfold liveB; rw [List.getElem?_eq_getElem hl]; simpa [cast_u32_usize] using hv
    · cases e
  · cases e

/-- `h` with the members, waits and IPC state `join` leaves. -/
def joinHeld (h : Held) (mem : alloc.vec.Vec (alloc.vec.Vec Std.U32)) (w : capabilities.core.waits.Waits)
    (i2 : Ipc) (sp : alloc.vec.Vec Std.U32) : Held :=
  { h with members := mem, waits := w, ipc := { i2 with space := sp } }

/-- The base after thread `t` joins: the bits its last wait took, a ghost
    only the wait refinement writes, are cleared, as `threadJoinPost` does. -/
def joinBase (base : Formal.Cap.St) (t : Nat) : Formal.Cap.St :=
  { base with ipc := { base.ipc with got := Formal.Cap.setF base.ipc.got t none } }

theorem join_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hfresh : Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) tid.val)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key tid = ok h') :
    h' = h ∨ Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) := by
  unfold capabilities.core.member.join at hstep
  cases eo : capabilities.core.life.Held.owned h group key with
  | fail _ => rw [eo] at hstep; cases hstep
  | div => rw [eo] at hstep; cases hstep
  | ok b =>
  rw [eo] at hstep; simp only [bind_tc_ok] at hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
  have hlive := owned_live h group key eo
  rw [if_pos rfl] at hstep
  simp only [lift, bind_tc_ok] at hstep
  cases e1 : alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (alloc.vec.Vec Std.U32)) h.members (UScalar.cast .Usize group) with
  | fail _ => rw [e1] at hstep; cases hstep
  | div => rw [e1] at hstep; cases hstep
  | ok v =>
  rw [e1] at hstep; simp only [bind_tc_ok] at hstep
  cases e2 : core.slice.Slice.contains core.cmp.PartialEqU32 (alloc.vec.Vec.deref v) tid with
  | fail _ => rw [e2] at hstep; cases hstep
  | div => rw [e2] at hstep; cases hstep
  | ok b1 =>
  rw [e2] at hstep; simp only [bind_tc_ok] at hstep
  cases b1
  swap
  · simp at hstep; exact Or.inl hstep.symm
  simp only [Bool.false_eq_true, if_false] at hstep
  have hm : (UScalar.cast .Usize group).val < h.members.length := by
    simp only [alloc.vec.Vec.index_slice_index] at e1
    unfold alloc.vec.Vec.index_usize at e1
    split at e1
    · cases e1
    · rename_i x hx
      have := (List.getElem?_eq_some_iff.mp hx).1
      scalar_tac
  simp only [alloc.vec.Vec.index_mut_slice_index] at hstep
  obtain ⟨m1, e3⟩ := imu_eq _ _ hm
  rw [e3] at hstep
  simp only [Std.bind_tc_ok] at hstep
  replace hstep : ((do
      let v2 ← alloc.vec.Vec.push m1 tid
      let i2 ← capabilities.core.ipc.types.Ipc.reset h.ipc tid
      let p2 ← alloc.vec.Vec.index_mut_usize i2.space (UScalar.cast UScalarTy.Usize tid)
      let w ← capabilities.core.waits.Waits.reach h.waits tid
      let w1 ← capabilities.core.waits.Waits.clear w tid
      ok (joinHeld h (h.members.set (UScalar.cast UScalarTy.Usize group) v2) w1 i2 (p2.2 group))) : Result Held) = ok h' := hstep
  cases e4 : alloc.vec.Vec.push m1 tid with
  | fail _ => rw [e4] at hstep; cases hstep
  | div => rw [e4] at hstep; cases hstep
  | ok v2 =>
  rw [e4] at hstep; simp only [bind_tc_ok] at hstep
  cases e5 : capabilities.core.ipc.types.Ipc.reset h.ipc tid with
  | fail _ => rw [e5] at hstep; cases hstep
  | div => rw [e5] at hstep; cases hstep
  | ok i2 =>
  rw [e5] at hstep; simp only [bind_tc_ok] at hstep
  obtain ⟨hq, hth, hsp, hin, hre⟩ := reset_ok h.ipc tid S i2 e5
  have hts : (UScalar.cast .Usize tid).val < i2.space.length := by
    have := hsp tid.val
    have hs : grown h.ipc.space.val (tid.val + 1) capabilities.core.ipc.types.NO_TABLE tid.val ≠ none := by
      unfold grown; split
      · rename_i hl; simp [List.getElem?_eq_getElem hl]
      · rw [if_pos (by omega)]; simp
    rw [← this] at hs
    rw [cast_u32_usize]
    cases e : i2.space.val[tid.val]? with
    | none => exact absurd e hs
    | some _ => exact lt_of_getElem?_some e
  obtain ⟨x6, e6⟩ := imu_eq _ _ hts
  rw [e6] at hstep; simp only [bind_tc_ok] at hstep
  cases e7 : capabilities.core.waits.Waits.reach h.waits tid with
  | fail _ => rw [e7] at hstep; cases hstep
  | div => rw [e7] at hstep; cases hstep
  | ok w =>
  rw [e7] at hstep; simp only [bind_tc_ok] at hstep
  cases e8 : capabilities.core.waits.Waits.clear w tid with
  | fail _ => rw [e8] at hstep; cases hstep
  | div => rw [e8] at hstep; cases hstep
  | ok w1 =>
  rw [e8] at hstep; simp only [bind_tc_ok] at hstep
  cases hstep
  right
  have hgl : group.val < h.tables.length := lt_of_liveB hlive
  have e : absI kd (joinBase base tid.val) h.tables
      { i2 with space := i2.space.set (UScalar.cast .Usize tid) group } h.clock =
      Formal.Cap.threadJoinPost (absI kd base h.tables h.ipc h.clock) group.val tid.val := by
    unfold absI abs joinBase Formal.Cap.threadJoinPost
    congr 1
    simp only [ipcAbs]
    congr 1
    all_goals funext q
    all_goals unfold Formal.Cap.setF
    · rw [hth q]; unfold grown
      by_cases hq : q = tid.val
      · simp [hq, tAbs]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.th.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.th.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (Nat.le_of_not_lt hl)).1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, tAbs, hb]
    · rw [hin q]; unfold grown
      have L : h.ipc.th.val.length = h.ipc.inbox.val.length := S.inbox
      by_cases hq : q = tid.val
      · simp [hq]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.inbox.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.inbox.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.2.1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
    · rw [hre q]; unfold grown
      have L : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply
      by_cases hq : q = tid.val
      · simp [hq]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.reply_to.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.reply_to.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.2.2
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
    · have hts' : tid.val < i2.space.val.length := by
        have := hts; rw [cast_u32_usize] at this; exact this
      simp only [alloc.vec.Vec.set, cast_u32_usize]
      rw [getElem?_set_nat _ _ _ _ hts']
      have L : h.ipc.th.val.length = h.ipc.space.val.length := S.space
      by_cases hq : q = tid.val
      · simp only [hq, if_true]; exact spaceAbs_of_lt hgl
      · simp only [if_neg hq]
        rw [hsp q]; unfold grown
        by_cases hl : q < h.ipc.space.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.space.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
  exact e ▸ Formal.Cap.Step.threadJoin _ _ _ hacts hfresh

#print axioms join_refines

end NonosExtraction.CapCoreView
