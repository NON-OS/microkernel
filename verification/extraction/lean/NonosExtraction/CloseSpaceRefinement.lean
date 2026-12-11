/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What a close does to spaces and member lists.** `close_loop_keeps`: the
Delete loop of `life::close` (src/capabilities/core/life.rs), as Aeneas
extracted it, changes only tables and clock, by partial correctness, with
no premise on the tables. `close_space`: a close either returns `Held`
unchanged or empties the member list of the process and leaves every
space slot as before or `NO_TABLE`, the slot of the process `NO_TABLE`.
-/
import NonosExtraction.ReachSpaceRefinement
import NonosExtraction.CapCoreCloseRefinesRefinement
import NonosExtraction.CapCoreUnlinkShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem close_loop_keeps (h : Held) (pid : Std.U32) (i slot : Std.Usize)
    (R : (alloc.vec.Vec capabilities.core.types.Table) × (alloc.vec.Vec Std.Usize) ×
      (alloc.vec.Vec (alloc.vec.Vec Std.U32)) × capabilities.core.objects.Objects ×
      capabilities.core.quota.Quota × capabilities.core.waits.Waits × Ipc ×
      capabilities.core.ipc.notify.Notes × Std.U64)
    (e : capabilities.core.life.close_loop h pid i slot = ok R) :
    R.2.2.1 = h.members ∧ R.2.2.2.2.2.2.1 = h.ipc := by
  unfold capabilities.core.life.close_loop at e
  refine loop_partial _ (fun x => x.1.members = h.members ∧ x.1.ipc = h.ipc)
    (fun R => R.2.2.1 = h.members ∧ R.2.2.2.2.2.2.1 = h.ipc) ?_ (h, slot) R ⟨rfl, rfl⟩ e
  rintro ⟨h1, s1⟩ ⟨hm, hi⟩ r er
  simp only at er
  unfold capabilities.core.life.close_loop.body at er
  obtain ⟨t, -, er⟩ := bind_ok_inv er
  simp only at er
  split at er
  · obtain ⟨o, -, er⟩ := bind_ok_inv er
    obtain ⟨⟨v, c⟩, -, er⟩ := bind_ok_inv er
    obtain ⟨s2, -, er⟩ := bind_ok_inv er
    cases er
    exact ⟨hm, hi⟩
  · cases er
    exact ⟨hm, hi⟩

theorem close_space (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    h' = h ∨ ((∃ _ : pid.val < h.members.val.length,
        h'.members.val = h.members.val.set pid.val (alloc.vec.Vec.new Std.U32)) ∧
      ∀ t (x : Std.U32), h'.ipc.space.val[t]? = some x →
        x = capabilities.core.ipc.types.NO_TABLE ∨ (t ≠ pid.val ∧ h.ipc.space.val[t]? = some x)) := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
  simp only [if_true] at hstep
  right
  obtain ⟨R, eR, hstep⟩ := bind_ok_inv hstep
  obtain ⟨o2, o6⟩ := close_loop_keeps h pid _ _ R eR
  obtain ⟨v, v1, v2, o, q, w, i1, n, i2⟩ := R
  simp only at hstep o2 o6
  subst o2 o6
  obtain ⟨⟨w0, i3⟩, ec, hstep⟩ := bind_ok_inv hstep
  obtain ⟨cs, -, -, clen, -⟩ := cancel_gone_ok _ h.ipc w0 i3 hL ec
  obtain ⟨i4, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨r0, rb⟩, eim, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at eim
  obtain ⟨-, rbe⟩ := imu_ok_inv eim
  subst rbe
  obtain ⟨v3, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i5, er5, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨s5, sb⟩, esp, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at esp
  obtain ⟨hsl, sbe⟩ := imu_ok_inv esp
  subst sbe
  obtain ⟨w1, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨t5, tb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, ob⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, mb⟩, emb, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at emb
  obtain ⟨hml, mbe⟩ := imu_ok_inv emb
  subst mbe
  obtain ⟨q1, -, hstep⟩ := bind_ok_inv hstep
  injection hstep with hh'
  subst hh'
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  refine ⟨⟨by rw [← hci]; exact hml, by simp only [alloc.vec.Vec.set, hci]⟩, ?_⟩
  intro t x hx
  have hsl' : pid.val < i5.space.val.length := by rw [← hci]; exact hsl
  simp only [alloc.vec.Vec.set, hci] at hx
  rw [getElem?_set_nat _ _ _ _ hsl'] at hx
  by_cases ht : t = pid.val
  · rw [if_pos ht] at hx; cases hx; exact Or.inl rfl
  · rw [if_neg ht] at hx
    rcases reset_space _ _ _ er5 t x hx with h0 | h1
    · exact Or.inl h0
    rcases reach_space _ _ _ er t x h1 with h0 | h2
    · exact Or.inl h0
    rw [cs] at h2
    exact Or.inr ⟨ht, h2⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.close_loop_keeps
#print axioms NonosExtraction.SpaceMember.close_space
