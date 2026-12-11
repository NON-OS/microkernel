/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Thread leaves in two paired runs (F-7).** `leave_refines` and
`leave_leader_refines` name the label of a leave that does not close and
changes the state (`.threadLeave tid`, taken by the process the thread acts
in). `Left`: their premises, the reply pairing discharged by the IPC
invariant. `leave_paired_left` and `leave_paired_right`: a leave of a
thread acting outside `D` extends one of two paired runs;
`leave_paired_both`: the same leave of a thread of a member of `D`, in two
kernel states, extends both.
-/

import NonosExtraction.CapCoreLeaveInvRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A leave that does not close and changes the kernel state. -/
structure Left (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (h' : Held) : Prop where
  shape : IpcShape h.ipc
  th : tid.val < h.ipc.th.val.length
  room : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val
  past : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none
  who : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val ≠ tid.val ∨
    (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = tid.val ∧
    (absI kd base h.tables h.ipc h.clock).maskOf tid.val ≠ none
  inv : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock)
  leave : capabilities.core.member.leave h group key tid = ok (false, h')
  moved : h' ≠ h

theorem leave_does {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {base : Formal.Cap.St}
    {h h' : Held} {group tid : Std.U32} {key : Std.Usize} (L : Left P kd base h group key tid h') :
    Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) (.threadLeave tid.val) := by
  rcases L.who with hsp | ⟨hl, hlv⟩
  · exact (leave_refines_inv P kd base h h' group key tid L.shape L.th L.room L.past hsp L.inv
      L.leave).resolve_left L.moved
  · exact (leave_leader_refines_inv P kd base h h' group key tid L.shape L.th L.room L.past hl hlv
      L.inv L.leave).resolve_left L.moved

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (D : Formal.Cap.Pid → Prop)
    {group tid : Std.U32}

/-- **A leave of a thread acting outside `D` extends the first of two paired runs.** -/
theorem leave_paired_left {base s0 t0 t1 : Formal.Cap.St} {h h' : Held} {key : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 (absI kd base h.tables h.ipc h.clock) t1)
    (L : Left P kd base h group key tid h')
    (hout : ¬ D ((absI kd base h.tables h.ipc h.clock).ipc.space tid.val))
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) t1 :=
  Formal.Cap.Paired.left_as r (leave_does L) hout N

/-- **A leave of a thread acting outside `D` extends the second of two paired runs.** -/
theorem leave_paired_right {base s0 t0 s1 : Formal.Cap.St} {h h' : Held} {key : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 s1 (absI kd base h.tables h.ipc h.clock))
    (L : Left P kd base h group key tid h')
    (hout : ¬ D ((absI kd base h.tables h.ipc h.clock).ipc.space tid.val))
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 s1 (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) :=
  Formal.Cap.Paired.right_as r (leave_does L) hout N

/-- **The same leave of a thread of a member of `D` extends two paired runs.** -/
theorem leave_paired_both {b1 b2 s0 t0 : Formal.Cap.St} {h1 h1' h2 h2' : Held}
    {k1 k2 : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 (absI kd b1 h1.tables h1.ipc h1.clock)
      (absI kd b2 h2.tables h2.ipc h2.clock))
    (L1 : Left P kd b1 h1 group k1 tid h1') (L2 : Left P kd b2 h2 group k2 tid h2')
    (hD : D ((absI kd b1 h1.tables h1.ipc h1.clock).ipc.space tid.val)) :
    Formal.Cap.Paired P D s0 t0 (absI kd (leaveBase b1 tid.val) h1'.tables h1'.ipc h1'.clock)
      (absI kd (leaveBase b2 tid.val) h2'.tables h2'.ipc h2'.clock) :=
  Formal.Cap.Paired.both_as r (leave_does L1) (leave_does L2) hD
end

#print axioms leave_paired_left
#print axioms leave_paired_right
#print axioms leave_paired_both

end NonosExtraction.CapCoreView
