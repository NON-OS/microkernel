/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The last leave keeps holdings inside any policy.** The last leave of a
group (`member::leave`, src/capabilities/core/member.rs, as Aeneas
extracted it) abandons the thread, which touches no slot, and closes the
table. `leave_last_holds_back`: every holding after it was one before,
from `close_holds_back` at the state `leave_last_refines` builds, where
the group still acts. `leave_last_confined`: holdings stay inside any
policy the start obeyed. The premises are those of `leave_last_refines`
that this needs.
-/
import NonosExtraction.CloseHoldsRefinement
import NonosExtraction.CapCoreLeaveLastRefinement
import NonosExtraction.JoinLeaveIntegrityRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem leave_last_holds_back (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base b' : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h'))
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (absI kd b' h'.tables h'.ipc h'.clock) p o) :
    Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o := by
  rcases leave_any kd base h h' group key tid S ht hn hpast (replyPair_of_ipcInv J tid.val) true hstep with
    ⟨hb, -⟩ | ⟨v2, h1, w, i2, -, -, a1, a2, e, ⟨hb, -⟩ | ⟨-, hclose⟩⟩
  · cases hb
  · cases hb
  generalize hsp' : i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE = sp at e hclose
  have hme : absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables (lvHeld h1 w i2 sp).ipc
      (lvHeld h1 w i2 sp).clock = Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
    simp only [lvHeld]; rw [a1, a2]; exact e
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
  have hm := close_holds_back P kd (leaveBase base tid.val) b' (lvHeld h1 w i2 sp) h' group key
    (by show Good P kd h1.tables; rw [a1]; exact G) h64
    (by show h1.clock.val + 4096 ≤ U64.max; rw [a2]; exact hclk) hacts' hclose hh
  obtain ⟨hd, k, hk, ho⟩ := hm
  have hk' : (absI kd (leaveBase base tid.val) h.tables (lvHeld h1 w i2 sp).ipc
      (lvHeld h1 w i2 sp).clock).lookup ⟨p, hd⟩ = some k := by rw [← a1]; exact hk
  refine ⟨hd, k, ?_, ho⟩
  rw [lookup_absI kd base (leaveBase base tid.val) h.tables h.ipc (lvHeld h1 w i2 sp).ipc h.clock
    (lvHeld h1 w i2 sp).clock]
  exact hk'

/-- **The last leave keeps holdings inside any policy the start obeyed.** -/
theorem leave_last_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base b' : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h'))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (absI kd b' h'.tables h'.ipc h'.clock) p o) : pas p o :=
  hin p o (leave_last_holds_back P kd base b' h h' group key tid S ht hn hpast G h64 hclk J hlive
    hlead hstep hh)

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.leave_last_holds_back
#print axioms NonosExtraction.SpaceMember.leave_last_confined
