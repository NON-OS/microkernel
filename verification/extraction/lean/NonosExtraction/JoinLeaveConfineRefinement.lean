/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Confinement over thread join and leave.** The join of a pid
`choose_pid` returned (`chosen_join_refines`) and a leave that does not
close (`leave_refines`) are one `Formal.Cap.Step` or leave the slots as
they were, so `same_or_step_confined` (`EntriesIntegrityRefinement.lean`)
holds of them: under `Formal.Cap.IpcInv`, holdings of the objects there
were stay inside a transfer-closed policy (`leave_confined`,
`chosen_join_confined`).
-/
import NonosExtraction.JoinLeaveIntegrityRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem leave_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val ≠ tid.val)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h'))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop) (hcl : Formal.Cap.TransferClosed pas)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hold : (absI kd base h.tables h.ipc h.clock).created o ≠ none)
    (hh : Formal.Cap.Holds (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) p o) :
    pas p o := by
  refine same_or_step_confined J ?_ pas hcl hin hold hh
  rcases leave_refines P kd base h h' group key tid S ht hn hpast hsp hpair hstep with rfl | st
  · exact Or.inl (lookup_absI _ _ _ _ _ _ _ _)
  · exact Or.inr st.step

theorem chosen_join_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize)
    {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool) (is_active : T)
    (current pid next : Std.U32)
    (hcall : ∀ p, ∃ b, inst.call is_active p = ok b)
    (htaken : ∀ p, PidFresh.Holds h.tables p → inst.call is_active p = ok true)
    (hlisted : ∀ (g : Nat) (p : Std.U32), Listed h g p.val → inst.call is_active p = ok true)
    (hchoose : nonos_m_process_core_table_pid_alloc.process.core.table.pid_alloc.choose_pid
      inst current is_active = ok (some (pid, next)))
    (S : IpcShape h.ipc) (hm : SpaceListed h)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key pid = ok h')
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop) (hcl : Formal.Cap.TransferClosed pas)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hold : (absI kd base h.tables h.ipc h.clock).created o ≠ none)
    (hh : Formal.Cap.Holds (absI kd (joinBase base pid.val) h'.tables h'.ipc h'.clock) p o) :
    pas p o := by
  refine same_or_step_confined J ?_ pas hcl hin hold hh
  rcases chosen_join_refines P kd base h h' group key inst is_active current pid next hcall htaken
    hlisted hchoose S hm hpast hn hacts hstep with rfl | st
  · exact Or.inl (lookup_absI _ _ _ _ _ _ _ _)
  · exact Or.inr st.step

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.leave_confined
#print axioms NonosExtraction.SpaceMember.chosen_join_confined
