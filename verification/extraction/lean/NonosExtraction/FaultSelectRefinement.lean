/-
  The thread a fault ends (src/process/exit/fault_select.rs), proved on the
  extracted code: `ends` is exactly the model's `selects`
  (formal/Formal/Cap/FaultGroup.lean): another thread than the faulting one,
  in the faulting thread's group, and live.
-/
import NonosExtraction.ModProcessExitFaultSelect.Funs
open Aeneas Aeneas.Std Result
open nonos_m_process_exit_fault_select
namespace NonosExtraction.FaultSelectRefinement

/-- `ends` never fails and is `q ≠ faulting ∧ q_tgid = tgid ∧ live`, the
    model's `selects`. -/
theorem ends_eq (q q_tgid : Std.U32) (q_live : Bool) (faulting tgid : Std.U32) :
    process.exit.fault_select.ends q q_tgid q_live faulting tgid =
      ok (decide (q ≠ faulting) && decide (q_tgid = tgid) && q_live) := by
  unfold process.exit.fault_select.ends
  by_cases h1 : q = faulting <;> by_cases h2 : q_tgid = tgid <;> simp [h1, h2]

/-- The faulting thread is never among those a pass ends. -/
theorem ends_not_self (q q_tgid : Std.U32) (q_live : Bool) (tgid : Std.U32) :
    process.exit.fault_select.ends q q_tgid q_live q tgid = ok false := by
  rw [ends_eq]; simp

/-- A thread of another group is never ended. -/
theorem ends_only_group (q q_tgid : Std.U32) (q_live : Bool) (faulting tgid : Std.U32)
    (h : q_tgid ≠ tgid) :
    process.exit.fault_select.ends q q_tgid q_live faulting tgid = ok false := by
  rw [ends_eq]; simp [h]

#print axioms ends_eq
#print axioms ends_not_self
#print axioms ends_only_group

end NonosExtraction.FaultSelectRefinement
