/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The join of a pid `allocate_tid` chose.** `allocate_tid`
(src/process/core/table/pid.rs) runs the extracted `choose_pid` with
`pid_taken`: `PROCESS_TABLE.is_taken_pid(p) || held::holds(p)`, and
`held::holds(p)` (src/capabilities/held.rs) is a live table at `p`.
`pidTaken` is that closure, with `inProc` for the process table half.
`allocated_join_refines`: the join of the pid it returns either leaves
`Held` as it was or is one `Formal.Cap.Step` of the abstraction. Of the
premises of `chosen_join_refines`, the closure returning (`hcall`) and the
`held::holds` half (`htaken`) are proved here; what remains is `hproc`, a
fact of the process table alone: a thread some member list holds is still
in it (`finalize::release_names` leaves the table before
`terminate_process` frees the pid).
-/
import NonosExtraction.ThreadJoinRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView NonosExtraction.PidFresh NonosExtraction.JoinFresh

/-- `pid_taken`: the process table holds `p`, or a capability table is live at `p`. -/
def pidTaken (inProc : Std.U32 → Bool) (h : Held) (p : Std.U32) : Bool :=
  inProc p || liveB h.tables p

/-- A Rust closure `Fn(u32) -> bool` with no captured state but its answer. -/
def boolFn : core.ops.function.Fn (Std.U32 → Bool) Std.U32 Bool :=
  { FnMutInst := { FnOnceInst := { call_once := fun f p => ok (f p) },
                   call_mut := fun f p => ok (f p, f) },
    call := fun f p => ok (f p) }

theorem holds_taken (inProc : Std.U32 → Bool) (h : Held) (p : Std.U32) (hp : Holds h.tables p) :
    pidTaken inProc h p = true := by
  obtain ⟨T, hT, hl⟩ := hp
  simp [pidTaken, liveB, hT, hl]

theorem allocated_join_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize)
    (inProc : Std.U32 → Bool) (current pid next : Std.U32)
    (hproc : ∀ (g : Nat) (p : Std.U32), Listed h g p.val → inProc p = true)
    (hchoose : nonos_m_process_core_table_pid_alloc.process.core.table.pid_alloc.choose_pid
      boolFn current (pidTaken inProc h) = ok (some (pid, next)))
    (S : IpcShape h.ipc) (hm : SpaceListed h)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key pid = ok h') :
    h' = h ∨ Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base pid.val) h'.tables h'.ipc h'.clock)
      (.threadJoin group.val pid.val) :=
  chosen_join_refines P kd base h h' group key boolFn (pidTaken inProc h) current pid next
    (fun p => ⟨_, rfl⟩)
    (fun p hp => by simp only [boolFn]; rw [holds_taken inProc h p hp])
    (fun g p hl => by simp [boolFn, pidTaken, hproc g p hl])
    hchoose S hm hpast hn hacts hstep

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.holds_taken
#print axioms NonosExtraction.SpaceMember.allocated_join_refines
