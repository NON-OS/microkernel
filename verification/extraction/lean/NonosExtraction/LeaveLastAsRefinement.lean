/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The last member leave, every step labelled (F-7).** `leave_kills`: a
leave that returns `true` leaves the table of the group dead, since the
close it ends with is made by the owner (`close_kills`). `dead_mask`: a
dead table has no class mask in the abstraction. `threadLeave_mask`: a
thread leave keeps every class mask. `leave_last_as`: so the first case of
`leave_last_refines`, a close that changes nothing, cannot happen, and the
whole leave is `.threadLeave tid`, a `DelChain` of `.delete group` and then
`.exit group`.
-/

import NonosExtraction.CapCoreLeaveLastRefinement
import NonosExtraction.CloseKillsRefinement
import NonosExtraction.PidFreshRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem leave_kills (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (h h' : Held)
    (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    liveB h'.tables group = false := by
  have eo := leave_owned h h' group key tid hstep
  rcases leave_any kd base h h' group key tid S ht hn hpast hpair true hstep with
    ⟨hb, -⟩ | ⟨v2, h1, w, i2, ea, -, -, -, -, ⟨hb, -⟩ | ⟨-, hclose⟩⟩
  · cases hb
  · cases hb
  have eo' := owned_mid h h1 group tid key v2 w i2
    (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE) ea
  rw [eo] at eo'
  exact close_kills _ h' group key eo' hclose

theorem dead_mask (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables) (ipc : Ipc)
    (clock : Std.U64) (g : Std.U32) (hd : liveB t g = false) :
    (absI kd base t ipc clock).maskOf g.val = none := by
  refine (NonosExtraction.PidFresh.maskOf_absI_none kd base t ipc clock g).2 ?_
  rintro ⟨T, hT, hl⟩
  unfold liveB at hd
  rw [hT] at hd
  simp [hl] at hd

theorem threadLeave_mask {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {t : Formal.Cap.Pid}
    (d : Formal.Cap.StepAs P s s' (.threadLeave t)) (q : Formal.Cap.Pid) :
    s'.maskOf q = s.maskOf q := by
  obtain ⟨st, e⟩ := d
  cases e <;> rfl

set_option maxHeartbeats 1000000 in
/-- **The last member leave, labelled**: `.threadLeave tid`, a chain of
    `.delete group` and `.exit group`, under the premises of
    `leave_last_refines`. -/
theorem leave_last_as (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (ht : tid.val < h.ipc.th.val.length) (hg : group.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hinv : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hown : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = group.val →
      u = group.val ∨ u = tid.val)
    (hin : tid.val ≠ group.val → (absI kd base h.tables h.ipc h.clock).ipc.inbox group.val = none)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    ∃ s, Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
        (Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val)
        (.threadLeave tid.val) ∧
      DelChain P group.val (Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val) s ∧
      Formal.Cap.StepAs P s
        (absI kd (closeBase (leaveBase base tid.val) group.val) h'.tables h'.ipc h'.clock)
        (.exit group.val) := by
  rcases leave_last_refines P kd base h h' group key tid S hL ht hg hn hpast hblk G h64 hclk hinv J
    hsp hlive hlead hown hin hstep with hs | r
  · have hm := threadLeave_mask hs group.val
    rw [dead_mask kd _ _ _ _ group (leave_kills kd base h h' group key tid S ht hn hpast
      (replyPair_of_ipcInv J tid.val) hstep)] at hm
    exact absurd hm.symm hlive
  · exact r

#print axioms leave_kills
#print axioms dead_mask
#print axioms threadLeave_mask
#print axioms leave_last_as

end NonosExtraction.CapCoreView
