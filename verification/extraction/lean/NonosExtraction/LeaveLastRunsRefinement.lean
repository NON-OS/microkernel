/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A last member leave keeps the run inside the reachable states (F-6).**
`leave_last_runs`: from a `Ready` state with a reachable abstraction, a
`member::leave` that returns `true` (the group closes) leaves a `Ready`
state whose abstraction, read with `closeBase` over `leaveBase`, is
reachable. The leave reaches a `Ready` state (`leave_mid_ready`) whose
abstraction is `threadLeavePost`, one step on (`leave_post_facts`); the
close from there passed the owner check (`owned_mid`), so it changes the
state (`close_kills`) and is a chain of steps (`close_refines`), and
`close_ready` carries `Ready` on.
-/

import NonosExtraction.CloseKillsRefinement
import NonosExtraction.LeaveReadyRefinement
import NonosExtraction.CloseReadyRefinement
import NonosExtraction.CapCoreMaskReadyRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreView

theorem leave_last_runs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (h64 : System.Platform.numBits = 64) (R : Ready P kd base (tabs h) h.ipc)
    (hr : Formal.Cap.Reachable P (absI kd base (tabs h) h.ipc h.clock))
    (ht : tid.val < h.ipc.th.val.length) (hg : group.val < h.ipc.th.val.length)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hsp : (absI kd base (tabs h) h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base (tabs h) h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base (tabs h) h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base (tabs h) h.ipc h.clock).ipc.space group.val = group.val)
    (hown : ∀ u, (absI kd base (tabs h) h.ipc h.clock).ipc.space u = group.val →
      u = group.val ∨ u = tid.val)
    (hin : tid.val ≠ group.val → (absI kd base (tabs h) h.ipc h.clock).ipc.inbox group.val = none)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    Ready P kd (closeBase (leaveBase base tid.val) group.val) (tabs h') h'.ipc ∧
    Formal.Cap.Reachable P
      (absI kd (closeBase (leaveBase base tid.val) group.val) (tabs h') h'.ipc h'.clock) := by
  have hinv := Formal.Cap.inv_reachable hr
  have J := Formal.Cap.ipcinv_reachable hr
  have eo := leave_owned h h' group key tid hstep
  rcases leave_any kd base h h' group key tid R.shape ht R.room
    (fun q hq => ⟨R.past q hq, (R.rest q hq).2.2⟩) (replyPair_of_ipcInv J _) true hstep with
    ⟨hb, -⟩ | ⟨v2, h1, w, i2, ea, er, a1, a2, e, ⟨hb, -⟩ | ⟨-, hclose⟩⟩
  · cases hb
  · cases hb
  obtain ⟨-, -, -, -, -, -, a7, -⟩ :=
    abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid R.shape ht ea
  simp only [memHeld] at a7
  have hth1 : tid.val < h1.ipc.th.val.length := by rw [a7, relTh_length]; exact ht
  obtain ⟨-, r2, -⟩ := reset_ok2 h1.ipc tid i2 hth1 er
  have Rm := ready_base (b' := leaveBase base tid.val)
    (leave_mid_ready P kd base h h1 group tid v2 w i2 R ht ea er a1) rfl rfl rfl rfl
  have eo' := owned_mid h h1 group tid key v2 w i2
    (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE) ea
  generalize hm : lvHeld h1 w i2
    (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE) = m
    at Rm hclose eo'
  rw [eo] at eo'
  have hme : absI kd (leaveBase base tid.val) m.tables m.ipc m.clock =
      Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
    rw [← hm]; simp only [lvHeld]; rw [a1, a2]; exact e
  have lth : m.ipc.th.val.length = h.ipc.th.val.length := by
    rw [← hm]; show i2.th.val.length = _; rw [r2, List.length_set, a7, relTh_length]
  have hclk' : m.clock.val + 4096 ≤ U64.max := by
    rw [← hm]; show h1.clock.val + 4096 ≤ _; rw [a2]; exact hclk
  obtain ⟨step1, F1, F2, F3, F4⟩ := leave_post_facts P (absI kd base h.tables h.ipc h.clock)
    tid.val group.val hinv J hsp hlive hlead hown hin
  have J' : Formal.Cap.IpcInv P (absI kd (leaveBase base tid.val) m.tables m.ipc m.clock) := by
    rw [hme]; exact F1
  have hg' : group.val < m.ipc.th.val.length := by rw [lth]; exact hg
  refine ⟨ready_base (close_ready P kd _ m h' group key Rm hg' h64 hclk' J'
    (by rw [hme]; exact F2) hclose) rfl rfl rfl rfl, ?_⟩
  rcases close_refines P kd (leaveBase base tid.val) m h' group key Rm.shape Rm.len hg' Rm.room
    (fun q hq => ⟨Rm.past q hq, (Rm.rest q hq).2.2⟩) Rm.blk Rm.good h64 hclk' J'
    (by rw [hme]; exact F2) (by rw [hme]; exact F3) (by rw [hme]; exact F4) hclose
    with e' | ⟨s, hs, st⟩
  · have k := close_kills m h' group key eo' hclose
    rw [e', owned_live m group key eo'] at k; cases k
  · rw [hme] at hs
    exact Formal.Cap.Reachable.step (steps_reachable (Formal.Cap.Reachable.step hr step1.step) hs.steps) st.step

end NonosExtraction.CapCoreView
