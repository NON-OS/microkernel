/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Runs of the core entries stay inside the reachable states (F-6).** `Runs`
is any sequence of `life::run` calls with any answers, class mask changes
(`mask::set_mask`, the mask within the ceiling, the clock with room) and
thread joins (`member::join` of a thread no table holds with an idle space
slot, `joinBase` on the ghost base), each by a caller that acts
(`Formal.Cap.Acts`); a join that changes nothing leaves the run where it was.
`runs_reachable`: from a `Ready` kernel state whose abstraction is
`Formal.Cap.Reachable`, every state such a sequence reaches is `Ready` and
its abstraction is reachable. A successful call is one step (`run_refines`),
a refused one changes nothing, a mask change is a chain of steps
(`set_mask_refines`), a join one step (`join_refines_held`), and
`run_ready`, `set_mask_ready` and `join_ready` carry `Ready` to the next
call. `runs_inv`: the invariants of the specification hold of each state.
-/

import NonosExtraction.CapCoreMaskReadyRefinement
import NonosExtraction.JoinReadyRefinement
import NonosExtraction.JoinFreshRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A sequence of core entries, each by a caller that acts, with the ghost base. -/
inductive Runs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : Held) : Formal.Cap.St → Held → Prop
  | refl : Runs P kd base h base h
  | call {b1 : Formal.Cap.St} {h1 h2 : Held} {pid : Std.U32} {key : Std.Usize}
      {call : capabilities.core.types.Call}
      {res : core.result.Result Unit capabilities.core.waits.Refused} :
      Runs P kd base h b1 h1 → Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) pid.val →
      capabilities.core.life.run h1 pid key call = ok (res, h2) → Runs P kd base h b1 h2
  | mask {b1 : Formal.Cap.St} {h1 h2 : Held} {pid : Std.U32} {key gone : Std.Usize}
      {m : Std.U64} : Runs P kd base h b1 h1 →
      Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) pid.val →
      h1.clock.val + 4096 ≤ U64.max → Formal.Within m.val P.ceiling →
      capabilities.core.mask.set_mask h1 pid key m = ok (gone, h2) → Runs P kd base h b1 h2
  | join {b1 : Formal.Cap.St} {h1 h2 : Held} {group tid : Std.U32} {key : Std.Usize} :
      Runs P kd base h b1 h1 →
      Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) group.val →
      ¬ PidFresh.Holds h1.tables tid → JoinFresh.SpaceIdle h1.ipc tid →
      capabilities.core.member.join h1 group key tid = ok h2 → h2 ≠ h1 →
      Runs P kd base h (joinBase b1 tid.val) h2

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
    · rw [heq]; exact Formal.Cap.Reachable.step (steps_reachable hr1 hst) hstep
  | @join b1 h1 h2 group tid key _ hacts hfree hidle e hne ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨ready_base (join_ready P kd b1 h1 h2 group key tid R1 e) rfl rfl rfl rfl, ?_⟩
    rcases JoinFresh.join_refines_held P kd b1 h1 h2 group key tid R1.shape
      (fun q hq => ⟨R1.past q hq, R1.rest q hq⟩) R1.room hfree hidle hacts e with heq | hst
    · exact absurd heq hne
    · exact Formal.Cap.Reachable.step hr1 hst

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
