/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A leave keeps one member list and one owner per table.** After
`member::leave` (src/capabilities/core/member.rs), as Aeneas extracted
it, `SameLen` still holds. `leave_len`: a leave that does not close
writes one member list in place and leaves the tables (`abandon_ok`)
and the owners (`abandon_owners`). `leave_last_close`: the last leave
hands `close` a state with its premises, the tables, owners and objects
it started with and as many member lists (`leave_last_refines`), so
`close_len` applies (`leave_last_len`). With the other `Len` theorems,
every writer of `Held`, `make` included (`make_len`), keeps `SameLen`.
-/
import NonosExtraction.LenCloseRefinement
import NonosExtraction.CapCoreLeaveLastRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem leave_len (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hl : SameLen h) (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    SameLen h' := by
  rcases leave_shape h h' group key tid S ht false hstep with
    ⟨-, rfl⟩ | ⟨hg, v2, h1, w, i2, -, hmem, htab, hown, -, -, -, ⟨-, rfl⟩ | ⟨hb, -⟩⟩
  · exact hl
  · unfold SameLen lvHeld at *
    simp only [hmem, htab, hown, alloc.vec.Vec.set, List.length_set]
    exact hl
  · cases hb

theorem leave_last_close (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (G : Good P kd h.tables) (hclk : h.clock.val + 4096 ≤ U64.max)
    (hinv : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    ∃ H : Held, capabilities.core.life.close H group key = ok h' ∧ Good P kd H.tables ∧
      H.clock.val + 4096 ≤ U64.max ∧
      Formal.Cap.IpcInv P (absI kd (leaveBase base tid.val) H.tables H.ipc H.clock) ∧
      Formal.Cap.Acts (absI kd (leaveBase base tid.val) H.tables H.ipc H.clock) group.val ∧
      H.tables = h.tables ∧ H.owners = h.owners ∧ H.objects = h.objects ∧
      H.members.val.length = h.members.val.length := by
  rcases leave_any kd base h h' group key tid S ht hn hpast (replyPair_of_ipcInv J tid.val) true hstep with
    ⟨hb, -⟩ | ⟨v2, h1, w, i2, ea, -, a1, a2, e, ⟨hb, -⟩ | ⟨-, hclose⟩⟩
  · cases hb
  · cases hb
  generalize hsp' : i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE = sp at e hclose
  have hme : absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables (lvHeld h1 w i2 sp).ipc
      (lvHeld h1 w i2 sp).clock = Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
    simp only [lvHeld]; rw [a1, a2]; exact e
  have step1 : Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val) := by
    by_cases hst : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = tid.val
    · have htg : tid.val = group.val := by rw [← hst, hsp]
      exact Formal.Cap.Step.threadLeaveLeader _ _ hst (by rw [htg]; exact hlive)
    · exact Formal.Cap.Step.threadLeave _ _ hst
  have J' : Formal.Cap.IpcInv P (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock) := by
    rw [hme]; exact Formal.Cap.ipcinv_step hinv J step1
  have hacts' : Formal.Cap.Acts (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock) group.val := by
    rw [hme]
    refine ⟨hlive, group.val, ?_, ?_⟩
    · show (if group.val = tid.val ∨ _ then Formal.Cap.TState.running else _) = _
      by_cases htg : tid.val = group.val
      · rw [if_pos (Or.inl htg.symm)]
      · rw [(hlead htg).1]; split <;> rfl
    · show Formal.Cap.setF _ tid.val tid.val group.val = group.val
      unfold Formal.Cap.setF
      by_cases htg : tid.val = group.val
      · rw [if_pos htg.symm]; exact htg
      · rw [if_neg (Ne.symm htg)]; exact (hlead htg).2
  obtain ⟨-, -, a3, -, -, -, -, -⟩ :=
    abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea
  have a4 := abandon_owners _ _ _ ea
  have a5 := abandon_objects _ _ _ ea
  simp only [memHeld] at a3 a4 a5
  refine ⟨lvHeld h1 w i2 sp, hclose, by show Good P kd h1.tables; rw [a1]; exact G,
    by show h1.clock.val + 4096 ≤ U64.max; rw [a2]; exact hclk, J', hacts', a1, a4, a5, ?_⟩
  show h1.members.val.length = _
  simp only [a3, alloc.vec.Vec.set, List.length_set]

theorem leave_last_len (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hinv : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hl : SameLen h) (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    SameLen h' := by
  obtain ⟨H, hc, G', hclk', J', hacts', a1, a4, -, a3⟩ := leave_last_close P kd base h h' group key
    tid S ht hn hpast G hclk hinv J hsp hlive hlead hstep
  refine close_len P kd _ H h' group key G' h64 hclk' J' hacts' ?_ hc
  unfold SameLen at *; rw [a1, a4, a3]; exact hl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.leave_len
#print axioms NonosExtraction.SpaceMember.leave_last_close
#print axioms NonosExtraction.SpaceMember.leave_last_len
