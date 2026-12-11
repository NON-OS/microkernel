/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread made from a chosen pid refines `threadJoin`.** Thread create
(src/process/core/table/thread_spawn.rs) takes its id from `allocate_tid`,
which runs the extracted `choose_pid` with `pid_taken`, and joins it to
its process through `held::join_thread`, which runs the extracted
`member::join`. `chosen_join_refines`: a join of the pid `choose_pid`
returned either leaves `Held` as it was or is one `Formal.Cap.Step` of
the abstraction, with no freshness taken as given. Its named premises
are what `pid_taken` reads: true on a live table (`htaken`, the
`held::holds` half) and true on a thread some member list holds
(`hlisted`: such a thread is still in the process table, since
`finalize::release_names` leaves the table before `terminate_process`
frees the pid), both over the tables the join runs on.
-/
import NonosExtraction.SpaceMemberRefinement
import NonosExtraction.PidFreshRefinement
import NonosExtraction.CapCoreLifeRunRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView NonosExtraction.PidFresh NonosExtraction.JoinFresh

theorem chosen_join_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize)
    {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool) (is_active : T)
    (current pid next : Std.U32)
    (hcall : ∀ p, ∃ b, inst.call is_active p = ok b)
    (htaken : ∀ p, Holds h.tables p → inst.call is_active p = ok true)
    (hlisted : ∀ (g : Nat) (p : Std.U32), Listed h g p.val → inst.call is_active p = ok true)
    (hchoose : nonos_m_process_core_table_pid_alloc.process.core.table.pid_alloc.choose_pid
      inst current is_active = ok (some (pid, next)))
    (S : IpcShape h.ipc) (hm : SpaceListed h)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key pid = ok h') :
    h' = h ∨ Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base pid.val) h'.tables h'.ipc h'.clock)
      (.threadJoin group.val pid.val) := by
  obtain ⟨-, -, hf⟩ :=
    spec_of (PidChoose.choose_pid_spec inst is_active hcall current) hchoose pid next rfl
  have hfree : ¬ Holds h.tables pid := fun hh => by rw [htaken pid hh] at hf; cases hf
  have hidle : SpaceIdle h.ipc pid := spaceIdle_of_member h pid hm
    (fun g hl => by rw [hlisted g pid hl] at hf; cases hf)
  exact join_refines_held P kd base h h' group key pid S hpast hn hfree hidle hacts hstep

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.chosen_join_refines
