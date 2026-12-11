/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The shape of a join.** `join_shape`: `member::join`
(src/capabilities/core/member.rs), as Aeneas extracted it, either returns
`Held` unchanged or appends the thread to the member list of the group,
resets its IPC slots (`reset_ok`) and writes the group into its space slot.
-/
import NonosExtraction.SpaceMemberRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem join_shape (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hstep : capabilities.core.member.join h group key tid = ok h') :
    h' = h ∨ ∃ (hm' : group.val < h.members.val.length) (v2 : alloc.vec.Vec Std.U32) (i2 : Ipc)
      (w1 : capabilities.core.waits.Waits),
      v2.val = (h.members.val[group.val]'hm').val ++ [tid] ∧
      tid.val < i2.space.val.length ∧
      (∀ q, i2.space.val[q]? = grown h.ipc.space.val (tid.val + 1)
        capabilities.core.ipc.types.NO_TABLE q) ∧
      capabilities.core.ipc.types.Ipc.reset h.ipc tid = ok i2 ∧
      h' = joinHeld h (h.members.set (UScalar.cast .Usize group) v2) w1 i2
        (i2.space.set (UScalar.cast .Usize tid) group) := by
  unfold capabilities.core.member.join at hstep
  cases eo : capabilities.core.life.Held.owned h group key with
  | fail _ => rw [eo] at hstep; cases hstep
  | div => rw [eo] at hstep; cases hstep
  | ok b =>
  rw [eo] at hstep; simp only [bind_tc_ok] at hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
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
  have hm' : (UScalar.cast .Usize group).val < h.members.length := by
    simp only [alloc.vec.Vec.index_slice_index] at e1
    unfold alloc.vec.Vec.index_usize at e1
    split at e1
    · cases e1
    · rename_i x hx
      have := (List.getElem?_eq_some_iff.mp hx).1
      scalar_tac
  simp only [alloc.vec.Vec.index_mut_slice_index] at hstep
  obtain ⟨m1, e3⟩ := imu_eq _ _ hm'
  have hm1 : m1 = h.members.val[(UScalar.cast .Usize group).val]'hm' := by
    rw [imu_eq' _ _ hm'] at e3; injection e3 with e3; exact (Prod.mk.inj e3).1.symm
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
  have hv2 := push_val _ _ _ e4
  cases e5 : capabilities.core.ipc.types.Ipc.reset h.ipc tid with
  | fail _ => rw [e5] at hstep; cases hstep
  | div => rw [e5] at hstep; cases hstep
  | ok i2 =>
  rw [e5] at hstep; simp only [bind_tc_ok] at hstep
  obtain ⟨-, -, hsp, -, -⟩ := reset_ok h.ipc tid S i2 e5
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
  have hgv : (UScalar.cast .Usize group).val = group.val := cast_u32_usize group
  have htv : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  refine Or.inr ⟨by rw [← hgv]; exact hm', v2, i2, w1, ?_, by rw [← htv]; exact hts, hsp, rfl, rfl⟩
  rw [hv2, hm1]; simp only [hgv]

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.join_shape
