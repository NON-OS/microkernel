/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The leave refinements with ReplyPair discharged.** ReplyPair, the premise
of `leave_refines` and `leave_leader_refines`, is the `replyPair` and
`replyBack` halves of `Formal.Cap.IpcInv` (`replyPair_of_ipcInv`). Every
specification step keeps that invariant (`Formal.Cap.ipcinv_step`), so it
holds in every reachable state (`ipcinv_reachable`). `leave_refines_inv`
and `leave_leader_refines_inv` take the invariant in its place.
-/

import NonosExtraction.CapCoreLeaveRefinement
import Formal.Cap.Ipc

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
namespace NonosExtraction.CapCoreView

/-- **ReplyPair holds wherever the IPC invariant does**, and so in every
    reachable state (`Formal.Cap.ipcinv_reachable`): `replyPair` and
    `replyBack` of `IpcInv` are its two halves. -/
theorem replyPair_of_ipcInv {P : Formal.Cap.Plat} {s : Formal.Cap.St} (J : Formal.Cap.IpcInv P s)
    (t : Nat) : ReplyPair s t :=
  ⟨fun q => ⟨fun hq => J.replyPair q t hq, fun hq => J.replyBack t q hq⟩,
    fun q hq => J.replyBack q t hq⟩

/-- `leave_refines` with ReplyPair discharged by the IPC invariant. -/
theorem leave_refines_inv (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val ≠ tid.val)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h' = h ∨ Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) (.threadLeave tid.val) :=
  leave_refines P kd base h h' group key tid S ht hn hpast hsp (replyPair_of_ipcInv J _) hstep

/-- `leave_leader_refines` with ReplyPair discharged by the IPC invariant. -/
theorem leave_leader_refines_inv (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hlead : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = tid.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf tid.val ≠ none)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h' = h ∨ Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) (.threadLeave tid.val) :=
  leave_leader_refines P kd base h h' group key tid S ht hn hpast hlead hlive
    (replyPair_of_ipcInv J _) hstep

#print axioms leave_refines_inv
#print axioms leave_leader_refines_inv

end NonosExtraction.CapCoreView
