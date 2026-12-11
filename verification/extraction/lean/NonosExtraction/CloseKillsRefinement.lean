/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A leave that closes runs a close that does change the state (F-6).**
`leave_owned`: a leave that returns `true` passed the owner check of the
group. `abandon_owners`: `abandon` keeps the owners and the tables, so the
owner check passes again where the close starts (`owned_mid`).
`close_kills`: a close that passes its owner check leaves the table of the
process dead, so it changes the state.
-/

import NonosExtraction.CapCoreLeaveLastRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreView

theorem leave_owned (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    capabilities.core.life.Held.owned h group key = ok true := by
  unfold capabilities.core.member.leave at hstep
  obtain ⟨b0, eo, hstep⟩ := bind_ok_inv hstep
  cases b0
  · cases hstep
  · exact eo

theorem abandon_owners (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) :
    h1.owners = h.owners ∧ h1.tables = h.tables := by
  unfold capabilities.core.outcome.abandon at e
  simp only [lift, bind_tc_ok] at e
  split at e
  · cases e; exact ⟨rfl, rfl⟩
  · obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    injection e with e; subst e; exact ⟨rfl, rfl⟩

theorem owned_mid (h h1 : Held) (group tid : Std.U32) (key : Std.Usize)
    (v2 : alloc.vec.Vec Std.U32) (w : capabilities.core.waits.Waits) (i2 : Ipc)
    (sp : alloc.vec.Vec Std.U32)
    (ea : capabilities.core.outcome.abandon
      (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) tid = ok h1) :
    capabilities.core.life.Held.owned (lvHeld h1 w i2 sp) group key =
      capabilities.core.life.Held.owned h group key := by
  obtain ⟨o1, t1⟩ := abandon_owners _ _ _ ea
  have ho : (lvHeld h1 w i2 sp).owners = h.owners := o1
  have ht : (lvHeld h1 w i2 sp).tables = h.tables := t1
  unfold capabilities.core.life.Held.owned
  rw [ho, ht]

theorem close_kills (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (eo : capabilities.core.life.Held.owned h pid key = ok true)
    (hstep : capabilities.core.life.close h pid key = ok h') : liveB h'.tables pid = false := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  rw [eo] at hstep
  simp only [bind_tc_ok, if_true] at hstep
  obtain ⟨Rl, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨v, v1, v2, o, q, w, i1, n, i2⟩ := Rl
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, _⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, _⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨t5, tb⟩, et, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at et
  obtain ⟨htl, tbe⟩ := imu_ok_inv et
  subst tbe
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  injection hstep with hh'
  subst hh'
  show liveB (v.set _ _) pid = false
  unfold liveB
  rw [alloc.vec.Vec.set_val_eq, cast_u32_usize,
    List.getElem?_set_self (by rw [← cast_u32_usize pid]; exact htl)]
  simp [capabilities.core.types.Table.EMPTY]

end NonosExtraction.CapCoreView
