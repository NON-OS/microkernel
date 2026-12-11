/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A PID with no live table has no class mask in the specification.**
`held::holds` of src/capabilities/held.rs reads
`h.tables.get(pid).is_some_and(|t| t.live)`; `Holds` is that read over the
extracted tables. `maskOf_absI_none` proves that `maskOf` of `absI` is
`none` exactly when `Holds` is false, which is the table half of
`Formal.Cap.Fresh` that `join_refines` takes as `hfresh`.
`choose_pid_fresh` carries it to the extracted `choose_pid`: under the
named premise `htaken` that the predicate answers true on a held table, as
`pid_taken` of src/process/core/table/pid.rs does through its `||`, the
PID it returns has no class mask in `absI` of those tables.
-/
import NonosExtraction.CapCoreIpcAbsRefinement
import NonosExtraction.PidChooseRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.PidFresh
open NonosExtraction.CapCoreView

/-- `held::holds`: a table sits at `pid` and is live. -/
def Holds (t : Tables) (pid : Std.U32) : Prop :=
  ∃ T, t.val[pid.val]? = some T ∧ T.live = true

theorem maskOf_absI_none (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (ipc : Ipc) (clock : Std.U64) (pid : Std.U32) :
    (absI kd base t ipc clock).maskOf pid.val = none ↔ ¬ Holds t pid := by
  have hb : pid.val < 2 ^ 32 := by scalar_tac
  unfold absI CapCoreView.abs Formal.Cap.St.maskOf Holds liveN
  simp only [hb, if_true]
  cases e : t.val[pid.val]? with
  | none => simp
  | some T => cases hT : T.live <;> simp [hT]

theorem choose_pid_fresh {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool)
    (is_active : T) (t : Tables)
    (hcall : ∀ p, ∃ b, inst.call is_active p = ok b)
    (htaken : ∀ p, Holds t p → inst.call is_active p = ok true) (current : Std.U32) :
    nonos_m_process_core_table_pid_alloc.process.core.table.pid_alloc.choose_pid
        inst current is_active
      ⦃ r => ∀ pid next, r = some (pid, next) → pid.val ≠ 0 ∧
        ∀ kd base ipc clock, (absI kd base t ipc clock).maskOf pid.val = none ⦄ := by
  apply WP.spec_mono (PidChoose.choose_pid_spec inst is_active hcall current)
  intro r hr pid next he
  obtain ⟨h0, -, hf⟩ := hr pid next he
  refine ⟨h0, fun kd base ipc clock => (maskOf_absI_none kd base t ipc clock pid).2 ?_⟩
  intro hh
  rw [htaken pid hh] at hf
  cases hf

end NonosExtraction.PidFresh

#print axioms NonosExtraction.PidFresh.maskOf_absI_none
#print axioms NonosExtraction.PidFresh.choose_pid_fresh
