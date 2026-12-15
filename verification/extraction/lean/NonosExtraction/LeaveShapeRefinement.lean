/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The shape of a leave.** `leave_shape`: `member::leave`
(src/capabilities/core/member.rs), as Aeneas extracted it, either returns
`Held` unchanged or keeps every other thread in the member list of the
group (`retain_keeps`, `RetainKeepsRefinement.lean`), keeps the tables,
their owners and the objects (`abandon_rest`), leaves the space slots to
its `reset` and the `NO_TABLE` it writes for the thread, and, when the
list is left empty, closes the group, as `Vec::is_empty`
(`Std/VecOps.lean`) decides (`is_empty_nil`).
-/
import NonosExtraction.SpaceCloseRefinement
import NonosExtraction.CapCoreLeaveRefinement
import NonosExtraction.RetainKeepsRefinement
import NonosExtraction.AbandonOwnersRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

/-- `Vec::is_empty` answers true only on an empty vector. -/
theorem is_empty_nil (v : alloc.vec.Vec Std.U32) (e : alloc.vec.Vec.is_empty Global v = ok true) :
    v.val = [] := by
  simp only [alloc.vec.Vec.is_empty, Result.ok.injEq, beq_iff_eq] at e
  exact List.eq_nil_of_length_eq_zero e

theorem leave_shape (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (b : Bool) (hstep : capabilities.core.member.leave h group key tid = ok (b, h')) :
    (b = false ∧ h' = h) ∨ ∃ (hm : group.val < h.members.val.length) (v2 : alloc.vec.Vec Std.U32)
      (h1 : Held) (w : capabilities.core.waits.Waits) (i2 : Ipc),
      (∀ y ∈ (h.members.val[group.val]'hm).val, y ≠ tid → y ∈ v2.val) ∧
      h1.members = h.members.set (UScalar.cast .Usize group) v2 ∧ h1.tables = h.tables ∧
      h1.owners = h.owners ∧ h1.objects = h.objects ∧ i2.space = h.ipc.space ∧ i2.th.val.length = h.ipc.th.val.length ∧
      ((b = false ∧ h' = lvHeld h1 w i2
          (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE)) ∨
        (b = true ∧ v2.val = [] ∧ capabilities.core.life.close (lvHeld h1 w i2
          (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE)) group key =
            ok h')) := by
  unfold capabilities.core.member.leave at hstep
  obtain ⟨b0, eo, hstep⟩ := bind_ok_inv hstep
  cases b0
  · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩
  simp only [if_true, lift, bind_tc_ok] at hstep
  obtain ⟨v, e1, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b1, e2, hstep⟩ := bind_ok_inv hstep
  cases b1
  · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩
  simp only [if_true, alloc.vec.Vec.index_mut_slice_index] at hstep
  have hm : (UScalar.cast .Usize group).val < h.members.val.length := by
    simp only [alloc.vec.Vec.index_slice_index] at e1
    unfold alloc.vec.Vec.index_usize at e1
    split at e1
    · cases e1
    · rename_i x hx; exact (List.getElem?_eq_some_iff.mp hx).1
  rw [imu_val _ _ hm] at hstep; simp only [bind_tc_ok] at hstep
  replace hstep : ((do
      let v2 ← alloc.vec.Vec.retain Global
        capabilities.core.member.leave.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool
        (h.members.val[(UScalar.cast .Usize group).val]'hm) tid
      let h1 ← capabilities.core.outcome.abandon (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) tid
      let w ← capabilities.core.waits.Waits.unlist h1.waits tid
      let i2 ← capabilities.core.ipc.types.Ipc.reset h1.ipc tid
      let p ← i2.space.index_mut_usize (UScalar.cast .Usize tid)
      let v4 ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (alloc.vec.Vec Std.U32))
        h1.members (UScalar.cast .Usize group)
      let b2 ← alloc.vec.Vec.is_empty Global v4
      if b2 = true then do
        let h2 ← capabilities.core.life.close (lvHeld h1 w i2 (p.2 capabilities.core.ipc.types.NO_TABLE)) group key
        ok (true, h2)
      else ok (false, lvHeld h1 w i2 (p.2 capabilities.core.ipc.types.NO_TABLE))) :
      Result (Bool × Held)) = ok (b, h') := hstep
  obtain ⟨v2, erv, hstep⟩ := bind_ok_inv hstep
  obtain ⟨h1, ea, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨x5, f5⟩, es, hstep⟩ := bind_ok_inv hstep
  obtain ⟨v4, ev4, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b2, eb2, hstep⟩ := bind_ok_inv hstep
  obtain ⟨a1, a2, a3, a4, a5, a6, a7, -⟩ :=
    abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea
  simp only [memHeld] at a1 a2 a3 a4 a5 a6 a7
  have hth1 : tid.val < h1.ipc.th.val.length := by rw [a7]; simp [relTh]; split <;> simp [ht]
  obtain ⟨r1, r2, -, -, -, -⟩ := reset_ok2 h1.ipc tid i2 hth1 er
  rw [(imu_ok_inv es).2] at hstep
  have hgv : (UScalar.cast .Usize group).val = group.val := cast_u32_usize group
  have hkeep : ∀ y ∈ (h.members.val[(UScalar.cast .Usize group).val]'hm).val, y ≠ tid → y ∈ v2.val := by
    unfold alloc.vec.Vec.retain at erv
    split at erv
    · rename_i r hr; injection erv with erv; subst erv; exact retain_keeps tid _ r hr
    · cases erv
    · cases erv
  right
  refine ⟨by rw [← hgv]; exact hm, v2, h1, w, i2, by simpa only [hgv] using hkeep, a3, a1,
    by rw [abandon_owners _ _ tid ea]; rfl, by rw [abandon_objects _ _ tid ea]; rfl,
    by rw [r1, a4], by rw [r2, a7]; simp [relTh]; split <;> simp, ?_⟩
  split at hstep
  · rename_i hb2
    obtain ⟨h2, ec, hstep⟩ := bind_ok_inv hstep
    injection hstep with hstep; injection hstep with hb hh; subst hb hh
    refine Or.inr ⟨rfl, ?_, ec⟩
    subst hb2
    have hv4 : v4 = v2 := by
      rw [a3] at ev4
      simp only [alloc.vec.Vec.index_slice_index, alloc.vec.Vec.set] at ev4
      unfold alloc.vec.Vec.index_usize at ev4
      have hg : (h.members.val.set (UScalar.cast .Usize group).val v2)[(UScalar.cast .Usize group).val]? =
          some v2 := List.getElem?_set_self hm
      simp only [alloc.vec.Vec.getElem?_Nat_eq, hg] at ev4
      injection ev4 with ev4; exact ev4.symm
    rw [← hv4]; exact is_empty_nil v4 eb2
  · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.leave_shape
