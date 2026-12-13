/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The state a last member leave closes from (F-6).** `leave_post_facts`:
when the leaving thread acts on the live table of its group, the pid of the
group runs on it (unless it is the thread that leaves), only those two act
on it and the inbox of the group pid is empty, `threadLeavePost` is one
step labelled `.threadLeave tid`, keeps `IpcInv`, and in it the group pid acts, is the only
thread on its table and holds no message: the premises of `close_refines`.
-/

import NonosExtraction.CapCoreLeaveRefinement
import Formal.Cap.StepAsLife

open Aeneas Aeneas.Std Result ControlFlow

namespace NonosExtraction.CapCoreView

theorem leave_post_facts (P : Formal.Cap.Plat) (s : Formal.Cap.St) (tid group : Nat)
    (hinv : Formal.Cap.Inv P s) (J : Formal.Cap.IpcInv P s)
    (hsp : s.ipc.space tid = group) (hlive : s.maskOf group ≠ none)
    (hlead : tid ≠ group → s.ipc.th group = .running ∧ s.ipc.space group = group)
    (hown : ∀ u, s.ipc.space u = group → u = group ∨ u = tid)
    (hin : tid ≠ group → s.ipc.inbox group = none) :
    Formal.Cap.StepAs P s (Formal.Cap.threadLeavePost s tid) (.threadLeave tid) ∧
    Formal.Cap.IpcInv P (Formal.Cap.threadLeavePost s tid) ∧
    Formal.Cap.Acts (Formal.Cap.threadLeavePost s tid) group ∧
    (∀ u, (Formal.Cap.threadLeavePost s tid).ipc.space u = group → u = group) ∧
    (Formal.Cap.threadLeavePost s tid).ipc.inbox group = none := by
  have step1 : Formal.Cap.StepAs P s (Formal.Cap.threadLeavePost s tid) (.threadLeave tid) := by
    by_cases hst : s.ipc.space tid = tid
    · have htg : tid = group := by rw [← hst, hsp]
      exact Formal.Cap.StepAs.threadLeaveLeader _ _ hst (by rw [htg]; exact hlive)
    · exact Formal.Cap.StepAs.threadLeave _ _ hst
  refine ⟨step1, Formal.Cap.ipcinv_step hinv J step1.step, ⟨hlive, group, ?_, ?_⟩, ?_, ?_⟩
  · show (if group = tid ∨ _ then Formal.Cap.TState.running else _) = _
    by_cases htg : tid = group
    · rw [if_pos (Or.inl htg.symm)]
    · rw [(hlead htg).1]; split <;> rfl
  · show Formal.Cap.setF _ tid tid group = group
    unfold Formal.Cap.setF
    by_cases htg : tid = group
    · rw [if_pos htg.symm]; exact htg
    · rw [if_neg (Ne.symm htg)]; exact (hlead htg).2
  · intro u hu
    change Formal.Cap.setF _ tid tid u = group at hu
    unfold Formal.Cap.setF at hu
    by_cases hut : u = tid
    · rw [if_pos hut] at hu; rw [hut]; exact hu
    · rw [if_neg hut] at hu
      rcases hown u hu with e | e
      · exact e
      · exact absurd e hut
  · show Formal.Cap.setF _ tid none group = none
    unfold Formal.Cap.setF
    by_cases htg : tid = group
    · rw [if_pos htg.symm]
    · rw [if_neg (Ne.symm htg)]; exact hin htg

end NonosExtraction.CapCoreView
