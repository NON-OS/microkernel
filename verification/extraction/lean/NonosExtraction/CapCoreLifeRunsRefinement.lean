/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Runs of the core entries stay inside the reachable states (F-6).**
`runs_reachable`: from a `Ready` kernel state whose abstraction is
`Formal.Cap.Reachable`, every state a run of core entries (`Runs`,
CapCoreRunsRefinement.lean) reaches is `Ready` and its abstraction is
reachable. A successful call is one step (`run_refines`), a refused one
changes nothing, a mask change is a chain of steps (`set_mask_refines`), a
join or a leave one step, a close a chain of steps (`close_refines`), and
`run_ready`, `set_mask_ready`, `join_ready`, `leave_ready` and
`close_ready` carry `Ready` on; a leave that closes the group is
`leave_last_runs`. `runs_inv`: the invariants of the
specification hold of each state.
-/

import NonosExtraction.CapCoreRunsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : Held) (b' : Formal.Cap.St) (h' : Held) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (R : Ready P kd base (tabs h) h.ipc)
    (hr : Formal.Cap.Reachable P (absI kd base (tabs h) h.ipc h.clock))
    (r : Runs P kd base h b' h')

include h64 hslots hkd R hr r in
/-- **Every state a run of core entries reaches is `Ready`, and its
    abstraction is a reachable state of the specification.** -/
theorem runs_reachable : Ready P kd b' (tabs h') h'.ipc ∧
    Formal.Cap.Reachable P (absI kd b' (tabs h') h'.ipc h'.clock) := by
  induction r with
  | refl => exact ⟨R, hr⟩
  | @call b1 h1 h2 pid key call res _ hacts e ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨run_ready P kd b1 h1 pid key call res h2 h64 R1 e, ?_⟩
    have hrf := run_refines P kd b1 h1 pid key call res h2 R1.good h64 hslots hkd hacts
      R1.shape R1.len R1.past R1.blk e
    by_cases hres : res = .Ok ()
    · exact Formal.Cap.Reachable.step hr1 (hrf.1 hres).step
    · rw [hrf.2 hres]; exact hr1
  | @mask b1 h1 h2 pid key gone m _ hacts hclk hceil e ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨set_mask_ready P kd b1 h1 pid key m gone h2 h64 R1 hclk hacts hceil e, ?_⟩
    rcases CapCoreMask.set_mask_refines P kd b1 h1 pid key m gone h2 R1.good h64 hclk hacts
      hceil R1.shape R1.len R1.past R1.blk e with rfl | ⟨s, hst, hstep, heq⟩
    · exact hr1
    · rw [heq]; exact Formal.Cap.Reachable.step (steps_reachable hr1 hst.steps) hstep.step
  | @join b1 h1 h2 group tid key _ hacts hfree hidle e hne ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨ready_base (join_ready P kd b1 h1 h2 group key tid R1 e) rfl rfl rfl rfl, ?_⟩
    rcases JoinFresh.join_refines_held P kd b1 h1 h2 group key tid R1.shape
      (fun q hq => ⟨R1.past q hq, R1.rest q hq⟩) R1.room hfree hidle hacts e with heq | hst
    · exact absurd heq hne
    · exact Formal.Cap.Reachable.step hr1 hst.step
  | @leave b1 h1 h2 group tid key _ ht hwho e hne ih =>
    obtain ⟨R1, hr1⟩ := ih
    have J := Formal.Cap.ipcinv_reachable hr1
    refine ⟨ready_base (leave_ready P kd b1 h1 h2 group key tid R1 ht
      (replyPair_of_ipcInv J _) e) rfl rfl rfl rfl, ?_⟩
    have hp := fun q hq => (⟨R1.past q hq, (R1.rest q hq).2.2⟩ :
      b1.ipc.th q = .running ∧ b1.ipc.replyTo q = none)
    rcases hwho with hsp | ⟨hl, hlv⟩
    · rcases leave_refines_inv P kd b1 h1 h2 group key tid R1.shape ht R1.room hp hsp J e
        with heq | hst
      · exact absurd heq hne
      · exact Formal.Cap.Reachable.step hr1 hst.step
    · rcases leave_leader_refines_inv P kd b1 h1 h2 group key tid R1.shape ht R1.room hp hl hlv J
        e with heq | hst
      · exact absurd heq hne
      · exact Formal.Cap.Reachable.step hr1 hst.step
  | @close b1 h1 h2 pid key _ hp hacts hclk hown hin e hne ih =>
    obtain ⟨R1, hr1⟩ := ih
    have J := Formal.Cap.ipcinv_reachable hr1
    refine ⟨ready_base (close_ready P kd b1 h1 h2 pid key R1 hp h64 hclk J hacts e)
      rfl rfl rfl rfl, ?_⟩
    rcases close_refines P kd b1 h1 h2 pid key R1.shape R1.len hp R1.room
      (fun q hq => ⟨R1.past q hq, (R1.rest q hq).2.2⟩) R1.blk R1.good h64 hclk J hacts hown hin
      e with heq | ⟨s, hst, hstep⟩
    · exact absurd heq hne
    · exact Formal.Cap.Reachable.step (steps_reachable hr1 hst.steps) hstep.step
  | @leaveLast b1 h1 h2 group tid key _ ht hg hclk hsp hlive hlead hown hin e ih =>
    obtain ⟨R1, hr1⟩ := ih
    exact leave_last_runs P kd b1 h1 h2 group key tid h64 R1 hr1 ht hg hclk hsp hlive hlead hown
      hin e

include h64 hslots hkd R hr r in
/-- **The invariants of the specification hold along every such run.** -/
theorem runs_inv : Formal.Cap.Inv P (absI kd b' (tabs h') h'.ipc h'.clock) ∧
    Formal.Cap.IpcInv P (absI kd b' (tabs h') h'.ipc h'.clock) ∧
    Formal.Cap.SpaceInv (absI kd b' (tabs h') h'.ipc h'.clock) := by
  have hr' := (runs_reachable P kd base h b' h' h64 hslots hkd R hr r).2
  exact ⟨Formal.Cap.inv_reachable hr', Formal.Cap.ipcinv_reachable hr',
    Formal.Cap.spaceinv_reachable hr'⟩
end

#print axioms runs_reachable
#print axioms runs_inv

end NonosExtraction.CapCoreView
