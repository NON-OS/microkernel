/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Runs of `life::run` and `set_mask` stay inside the reachable states
(F-6).** `Runs` is any sequence of `life::run` calls with any answers and of
class mask changes (`mask::set_mask`, the mask within the ceiling, the clock
with room), each by a caller that acts (`Formal.Cap.Acts`). `runs_reachable`: from a `Ready`
kernel state whose abstraction is `Formal.Cap.Reachable`, every state such a
sequence reaches is `Ready` and its abstraction is reachable. A call that
returns `Ok` is one specification step (`run_refines`), a refused call
changes nothing, a mask change is a chain of steps (`set_mask_refines`), and
`run_ready` and `set_mask_ready` carry `Ready` to the next call, so no
premise on the kernel state is left after the first. `runs_inv`: the
invariants of the specification hold of every such state.
-/

import NonosExtraction.CapCoreMaskReadyRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A sequence of `life::run` and `set_mask` calls, each by a caller that acts. -/
inductive Runs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) : capabilities.core.life.Held → Prop
  | refl : Runs P kd base h h
  | call {h1 h2 : capabilities.core.life.Held} {pid : Std.U32} {key : Std.Usize}
      {call : capabilities.core.types.Call}
      {res : core.result.Result Unit capabilities.core.waits.Refused} :
      Runs P kd base h h1 → Formal.Cap.Acts (absI kd base (tabs h1) h1.ipc h1.clock) pid.val →
      capabilities.core.life.run h1 pid key call = ok (res, h2) → Runs P kd base h h2
  | mask {h1 h2 : capabilities.core.life.Held} {pid : Std.U32} {key gone : Std.Usize}
      {m : Std.U64} : Runs P kd base h h1 →
      Formal.Cap.Acts (absI kd base (tabs h1) h1.ipc h1.clock) pid.val →
      h1.clock.val + 4096 ≤ U64.max → Formal.Within m.val P.ceiling →
      capabilities.core.mask.set_mask h1 pid key m = ok (gone, h2) → Runs P kd base h h2

section
variable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : capabilities.core.life.Held) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (R : Ready P kd base (tabs h) h.ipc)
    (hr : Formal.Cap.Reachable P (absI kd base (tabs h) h.ipc h.clock))
    (r : Runs P kd base h h')

include h64 hslots hkd R hr r in
/-- **Every state a run of `life::run` calls reaches is `Ready`, and its
    abstraction is a reachable state of the specification.** -/
theorem runs_reachable : Ready P kd base (tabs h') h'.ipc ∧
    Formal.Cap.Reachable P (absI kd base (tabs h') h'.ipc h'.clock) := by
  induction r with
  | refl => exact ⟨R, hr⟩
  | @call h1 h2 pid key call res _ hacts e ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨run_ready P kd base h1 pid key call res h2 h64 R1 e, ?_⟩
    have hrf := run_refines P kd base h1 pid key call res h2 R1.good h64 hslots hkd hacts
      R1.shape R1.len R1.past R1.blk e
    by_cases hres : res = .Ok ()
    · exact Formal.Cap.Reachable.step hr1 (hrf.1 hres).step
    · rw [hrf.2 hres]; exact hr1
  | @mask h1 h2 pid key gone m _ hacts hclk hceil e ih =>
    obtain ⟨R1, hr1⟩ := ih
    refine ⟨set_mask_ready P kd base h1 pid key m gone h2 h64 R1 hclk hacts hceil e, ?_⟩
    rcases CapCoreMask.set_mask_refines P kd base h1 pid key m gone h2 R1.good h64 hclk hacts
      hceil R1.shape R1.len R1.past R1.blk e with rfl | ⟨s, hst, hstep, heq⟩
    · exact hr1
    · rw [heq]; exact Formal.Cap.Reachable.step (steps_reachable hr1 hst) hstep

include h64 hslots hkd R hr r in
/-- **The invariants of the specification hold along every such run.** -/
theorem runs_inv : Formal.Cap.Inv P (absI kd base (tabs h') h'.ipc h'.clock) ∧
    Formal.Cap.IpcInv P (absI kd base (tabs h') h'.ipc h'.clock) ∧
    Formal.Cap.SpaceInv (absI kd base (tabs h') h'.ipc h'.clock) := by
  have hr' := (runs_reachable P kd base h h' h64 hslots hkd R hr r).2
  exact ⟨Formal.Cap.inv_reachable hr', Formal.Cap.ipcinv_reachable hr',
    Formal.Cap.spaceinv_reachable hr'⟩
end

#print axioms runs_reachable
#print axioms runs_inv

end NonosExtraction.CapCoreView
